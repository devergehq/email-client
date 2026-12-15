//! Checks a download must pass before it is staged (REQ-PLT-14, D156; ported from Allele
//! DEV-1494).
//!
//! In order: the zip's sha256 matches the release's `.sha256` asset; the app inside passes
//! `codesign --verify --deep --strict` against the team's requirement; and its
//! `CFBundleShortVersionString` equals the tag. Any failure discards the download.

use std::io::Read;
use std::path::Path;
use std::process::Command;

use sha2::{Digest, Sha256};

/// The code requirement a bundle must satisfy: an Apple-issued Developer ID chain whose
/// leaf certificate names `team`.
pub fn requirement(team: &str) -> String {
    format!("anchor apple generic and certificate leaf[subject.OU] = \"{team}\"")
}

/// The digest in a `.sha256` file, as `shasum -a 256` writes it (`<hex>  <file name>`).
/// Lower-cased. `None` unless the first word is 64 hex digits.
pub fn parse_sha256_file(text: &str) -> Option<String> {
    let first = text.split_whitespace().next()?;
    (first.len() == 64 && first.bytes().all(|b| b.is_ascii_hexdigit())).then(|| first.to_ascii_lowercase())
}

/// Whether two hex digests are the same.
pub fn digests_match(expected: &str, actual: &str) -> bool {
    !expected.is_empty() && expected.eq_ignore_ascii_case(actual)
}

/// The sha256 of a file, lower-case hex.
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Check `file` against the digest in the `.sha256` text.
pub fn check_sha256(file: &Path, sha256_text: &str) -> Result<(), String> {
    let expected = parse_sha256_file(sha256_text).ok_or_else(|| "the .sha256 file does not hold a sha256 digest".to_string())?;
    let actual = sha256_file(file).map_err(|e| format!("could not read the download: {e}"))?;
    if digests_match(&expected, &actual) {
        Ok(())
    } else {
        Err(format!("sha256 mismatch: expected {expected}, the download is {actual}"))
    }
}

/// The arguments to `codesign` that verify `app` against `requirement`.
pub fn codesign_args(app: &Path, requirement: &str) -> Vec<String> {
    vec![
        "--verify".to_string(),
        "--deep".to_string(),
        "--strict".to_string(),
        // A leading `=` makes the argument the requirement's text, not a file holding it.
        format!("--test-requirement=={requirement}"),
        app.to_string_lossy().into_owned(),
    ]
}

/// Run `codesign --verify` on `app` against `requirement`.
pub fn codesign_verify(app: &Path, requirement: &str) -> Result<(), String> {
    let out = Command::new("/usr/bin/codesign")
        .args(codesign_args(app, requirement))
        .output()
        .map_err(|e| format!("could not run codesign: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("codesign rejected {}: {}", app.display(), String::from_utf8_lossy(&out.stderr).trim()))
    }
}

/// The bundle's `CFBundleShortVersionString`.
pub fn bundle_version(app: &Path) -> Result<String, String> {
    let plist = app.join("Contents/Info.plist");
    let out = Command::new("/usr/libexec/PlistBuddy")
        .arg("-c")
        .arg("Print :CFBundleShortVersionString")
        .arg(&plist)
        .output()
        .map_err(|e| format!("could not run PlistBuddy: {e}"))?;
    if !out.status.success() {
        return Err(format!("could not read the version from {}", plist.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELLO_SHA: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    #[test]
    fn plt_14_requirement_names_the_team_under_apples_anchor() {
        assert_eq!(requirement("X5QKPRCC72"), "anchor apple generic and certificate leaf[subject.OU] = \"X5QKPRCC72\"");
    }

    #[test]
    fn plt_14_sha256_file_parses_shasum_output() {
        let text = format!("{}  Fini-v0.2.0-macos.zip\n", HELLO_SHA.to_uppercase());
        assert_eq!(parse_sha256_file(&text).as_deref(), Some(HELLO_SHA));
    }

    #[test]
    fn plt_14_sha256_file_rejects_anything_that_is_not_a_digest() {
        for bad in ["", "abc  Fini.zip", &format!("{}g  x", &HELLO_SHA[..63]), "<html>Not Found</html>"] {
            assert_eq!(parse_sha256_file(bad), None, "{bad}");
        }
    }

    #[test]
    fn plt_14_a_matching_download_passes_and_a_tampered_one_fails() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("Fini-v0.2.0-macos.zip");
        std::fs::write(&f, "hello").unwrap();
        assert_eq!(check_sha256(&f, &format!("{HELLO_SHA}  Fini-v0.2.0-macos.zip")), Ok(()));
        std::fs::write(&f, "hellO").unwrap();
        let err = check_sha256(&f, &format!("{HELLO_SHA}  Fini-v0.2.0-macos.zip")).unwrap_err();
        assert!(err.starts_with("sha256 mismatch"), "{err}");
        assert!(!digests_match("", ""));
    }

    #[test]
    fn plt_14_codesign_is_asked_for_a_strict_deep_check_against_the_requirement() {
        let args = codesign_args(Path::new("/tmp/Fini.app"), &requirement("X5QKPRCC72"));
        assert_eq!(&args[..3], ["--verify", "--deep", "--strict"]);
        assert_eq!(args[3], "--test-requirement==anchor apple generic and certificate leaf[subject.OU] = \"X5QKPRCC72\"");
        assert_eq!(args[4], "/tmp/Fini.app");
    }
}
