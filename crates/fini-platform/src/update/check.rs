//! One update check: read the release list, download, verify, stage (REQ-PLT-14, D156;
//! ported from Allele DEV-1494). Blocking; the app runs it on a background thread.
//!
//! HTTP goes through the system `curl`: four requests a day do not justify an HTTP client
//! in the platform crate, and `/usr/bin/curl` ships with every macOS, follows GitHub's
//! redirect to its asset CDN, and uses the system's TLS and proxy settings. Every URL is
//! checked against [`super::url_allowed`] first, and redirects are HTTPS-only.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::release::{self, Candidate, Selection, Version};
use super::verify;

/// The file in the cache root that records a failed install, written by the swap helper
/// and read at the next launch.
pub const FAILURE_FILE: &str = "last-update-failure";

/// Where updates are downloaded and staged: `~/Library/Caches/<bundle id>/updates`.
pub fn cache_root() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Library/Caches").join(crate::identity::BUNDLE_ID).join("updates"))
}

/// Record why an install failed, for the next launch to show.
pub fn record_failure(root: &Path, why: &str) {
    let _ = std::fs::create_dir_all(root);
    if let Err(e) = std::fs::write(root.join(FAILURE_FILE), why) {
        tracing::warn!("update: could not record the failure: {e}");
    }
}

/// Read and clear the recorded failure, if any.
pub fn take_failure(root: &Path) -> Option<String> {
    let path = root.join(FAILURE_FILE);
    let why = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let why = why.trim().to_string();
    (!why.is_empty()).then_some(why)
}

/// A verified update, ready to swap in at quit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Staged {
    pub version: Version,
    /// The verified `Fini.app` in the cache.
    pub app: PathBuf,
    /// The release's page, for "Release notes".
    pub release_url: String,
}

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    UpToDate,
    /// The newest release is the one already staged.
    AlreadyStaged,
    /// A newer release exists but its assets are not uploaded yet.
    Incomplete(Version),
    Staged(Staged),
    /// Why the check, download or verification failed. Nothing was staged.
    Failed(String),
}

/// Run one check against GitHub. `team` is the Team ID the download must be signed by;
/// `staged` is the version already staged, if any.
pub fn run(team: &str, current: Version, staged: Option<Version>) -> Outcome {
    let Some(root) = cache_root() else {
        return Outcome::Failed("no cache folder".to_string());
    };
    let json = match curl_get(&release::releases_url()) {
        Ok(json) => json,
        Err(e) => return Outcome::Failed(format!("could not reach GitHub: {e}")),
    };
    let releases = match release::parse_releases(&json) {
        Ok(r) => r,
        Err(e) => return Outcome::Failed(format!("unexpected release list: {e}")),
    };
    let candidate = match release::select(current, &releases) {
        Selection::UpToDate => return Outcome::UpToDate,
        Selection::Incomplete(v) => return Outcome::Incomplete(v),
        Selection::Ready(c) => c,
    };
    if staged == Some(candidate.version) {
        return Outcome::AlreadyStaged;
    }
    match fetch_and_verify(&root, &candidate, &verify::requirement(team)) {
        Ok(app) => {
            tracing::info!("update: v{} verified and staged at {}", candidate.version, app.display());
            Outcome::Staged(Staged { version: candidate.version, app, release_url: candidate.release_url })
        }
        Err(e) => {
            tracing::warn!("update: v{} discarded: {e}", candidate.version);
            Outcome::Failed(e)
        }
    }
}

/// Download the zip and its `.sha256`, check the digest, unzip, check the signature and the
/// version. On any failure the version's folder is removed, so nothing half-checked stays;
/// on success every other version's folder is.
fn fetch_and_verify(root: &Path, c: &Candidate, requirement: &str) -> Result<PathBuf, String> {
    let dir = root.join(c.version.to_string());
    let result = (|| {
        // Start clean: a folder left by an interrupted run is not trusted.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        let (zip_name, _) = release::asset_names(&c.tag);
        let zip = dir.join(&zip_name);
        curl_download(&c.zip_url, &zip)?;
        let sha_text = String::from_utf8_lossy(&curl_get(&c.sha256_url)?).into_owned();
        verify::check_sha256(&zip, &sha_text)?;
        let extract = dir.join("extract");
        run_tool(Command::new("/usr/bin/ditto").arg("-x").arg("-k").arg(&zip).arg(&extract), "ditto")?;
        let _ = std::fs::remove_file(&zip);
        staged_app_checks(&extract.join("Fini.app"), c.version, |app| verify::codesign_verify(app, requirement), verify::bundle_version)
    })();
    match &result {
        // Older staged versions go only once this one is verified, so a failed download
        // never deletes an update that is ready to install.
        Ok(_) => clear_other_versions(root, c.version),
        Err(_) => {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
    result
}

/// The checks an unzipped app must pass: it exists, its signature satisfies the team
/// requirement, and its version equals the release's.
pub fn staged_app_checks(
    app: &Path,
    want: Version,
    signature: impl FnOnce(&Path) -> Result<(), String>,
    version_of: impl FnOnce(&Path) -> Result<String, String>,
) -> Result<PathBuf, String> {
    if !app.is_dir() {
        return Err("the zip does not contain Fini.app".to_string());
    }
    signature(app)?;
    let got = version_of(app)?;
    if Version::parse(&got) != Some(want) {
        return Err(format!("the app inside says version {got}, the release is v{want}"));
    }
    Ok(app.to_path_buf())
}

/// Remove staged or partial downloads of any version but `keep`.
fn clear_other_versions(root: &Path, keep: Version) {
    let Ok(entries) = std::fs::read_dir(root) else { return };
    let keep = keep.to_string();
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy() != keep && entry.path().is_dir() {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// The common `curl` arguments: HTTPS only (redirects too), fail on HTTP errors, follow
/// redirects, bounded time.
fn curl() -> Command {
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args([
        "--silent",
        "--show-error",
        "--fail",
        "--location",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--connect-timeout",
        "20",
        "--max-time",
        "900",
        "--retry",
        "2",
        "--header",
        "Accept: application/vnd.github+json",
        "--user-agent",
        concat!("Fini/", env!("CARGO_PKG_VERSION")),
    ]);
    cmd
}

fn allowed(url: &str) -> Result<(), String> {
    if super::url_allowed(url) {
        Ok(())
    } else {
        Err(format!("{url} is not an allowed update host"))
    }
}

fn curl_get(url: &str) -> Result<Vec<u8>, String> {
    allowed(url)?;
    let out = curl().arg(url).output().map_err(|e| format!("could not run curl: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!("{url}: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}

fn curl_download(url: &str, dest: &Path) -> Result<(), String> {
    allowed(url)?;
    run_tool(curl().arg("--output").arg(dest).arg(url), "curl")
}

fn run_tool(cmd: &mut Command, name: &str) -> Result<(), String> {
    let out = cmd.output().map_err(|e| format!("could not run {name}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("{name} failed: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    fn app_dir() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("Fini.app");
        std::fs::create_dir_all(&app).unwrap();
        (dir, app)
    }

    #[test]
    fn plt_14_a_staged_app_whose_version_differs_from_the_tag_is_rejected() {
        let (_d, app) = app_dir();
        let err = staged_app_checks(&app, v("0.2.0"), |_| Ok(()), |_| Ok("0.1.9".into())).unwrap_err();
        assert!(err.contains("0.1.9"), "{err}");
        assert_eq!(staged_app_checks(&app, v("0.2.0"), |_| Ok(()), |_| Ok("0.2.0".into())), Ok(app.clone()));
    }

    #[test]
    fn plt_14_a_staged_app_failing_the_signature_check_is_rejected() {
        let (_d, app) = app_dir();
        let err = staged_app_checks(&app, v("0.2.0"), |_| Err("codesign rejected".into()), |_| Ok("0.2.0".into())).unwrap_err();
        assert_eq!(err, "codesign rejected");
    }

    #[test]
    fn plt_14_a_zip_without_fini_app_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let err = staged_app_checks(&dir.path().join("Fini.app"), v("0.2.0"), |_| Ok(()), |_| Ok("0.2.0".into())).unwrap_err();
        assert!(err.contains("does not contain Fini.app"));
    }

    #[test]
    fn plt_14_a_url_off_the_allowed_hosts_is_never_fetched() {
        let dir = tempfile::tempdir().unwrap();
        let err = curl_download("https://evil.example/Fini.zip", &dir.path().join("x")).unwrap_err();
        assert!(err.contains("not an allowed update host"));
        assert!(curl_get("http://github.com/devergehq/fini").is_err());
    }

    #[test]
    fn plt_14_a_recorded_failure_is_read_once() {
        let dir = tempfile::tempdir().unwrap();
        record_failure(dir.path(), "could not move the new version into place\n");
        assert_eq!(take_failure(dir.path()).as_deref(), Some("could not move the new version into place"));
        assert_eq!(take_failure(dir.path()), None);
    }

    #[test]
    fn plt_14_other_versions_are_cleared_before_staging() {
        let dir = tempfile::tempdir().unwrap();
        for d in ["0.1.9", "0.2.0"] {
            std::fs::create_dir_all(dir.path().join(d)).unwrap();
        }
        std::fs::write(dir.path().join(FAILURE_FILE), "x").unwrap();
        clear_other_versions(dir.path(), v("0.2.0"));
        assert!(!dir.path().join("0.1.9").exists());
        assert!(dir.path().join("0.2.0").exists());
        assert!(dir.path().join(FAILURE_FILE).exists());
    }
}
