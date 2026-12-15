//! Where Fini runs from, and the helper that swaps the new version in after
//! it quits (REQ-PLT-14, D156; ported from Fini DEV-1494).
//!
//! The swap cannot happen while Fini is running, so at quit Fini starts a
//! small detached shell script and exits. The script waits for Fini's
//! process to go away, copies the staged app next to the installed one, and
//! then swaps them with two renames. If any step fails the installed app is
//! left where it was, and still launches.

use std::ffi::CString;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The `.app` bundle an executable runs from: the nearest ancestor whose name
/// ends in `.app`. `None` for a bare binary (`cargo run` without the bundling
/// runner, or a test).
pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .find(|p| p.extension().is_some_and(|ext| ext == "app"))
        .map(Path::to_path_buf)
}

/// Whether this user can write both the bundle and the folder it is in. The
/// swap renames the bundle, which needs the folder; the copy needs the bundle.
pub fn is_writable(bundle: &Path) -> bool {
    let writable = |p: &Path| {
        CString::new(p.as_os_str().as_encoded_bytes())
            // SAFETY: `access` only reads the NUL-terminated path it is given.
            .map(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0)
            .unwrap_or(false)
    };
    writable(bundle) && bundle.parent().is_some_and(writable)
}

/// The swap helper. Positional arguments, never interpolated into the text:
/// `$1` Fini's pid, `$2` the installed bundle, `$3` the staged bundle,
/// `$4` `1` to relaunch afterwards, `$5` the log file, `$6` the file that
/// records a failure for the next launch to show.
pub const HELPER_SCRIPT: &str = r#"#!/bin/sh
# Fini update helper (REQ-PLT-14, D156; ported from Fini DEV-1494). Started by Fini as it quits.
pid="$1"; target="$2"; staged="$3"; relaunch="$4"; log="$5"; failure="$6"
exec >>"$log" 2>&1
say() { echo "$(date '+%Y-%m-%dT%H:%M:%S') update-helper: $*"; }
say "waiting for pid $pid to exit"
i=0
while kill -0 "$pid" 2>/dev/null; do
  i=$((i + 1))
  if [ "$i" -gt 600 ]; then say "Fini did not exit within 60s; not updating"; exit 1; fi
  sleep 0.1
done
new="$target.new"
old="$target.old"
fail() {
  say "failed: $1; the installed app is unchanged"
  printf '%s\n' "$1" >"$failure"
  rm -rf "$new"
  if [ "$relaunch" = 1 ] && [ -d "$target" ]; then /usr/bin/open "$target"; fi
  exit 1
}
[ -d "$staged" ] || fail "no staged app at $staged"
rm -rf "$new" "$old"
# Copy first, beside the installed app, so the swap below is two renames on
# one volume and the installed app is not touched until the copy is whole.
/usr/bin/ditto "$staged" "$new" || fail "could not copy the new version"
mv "$target" "$old" || fail "could not move the installed app aside"
if ! mv "$new" "$target"; then
  if mv "$old" "$target"; then
    fail "could not move the new version into place"
  fi
  # The rollback failed too: the app is at $old. Keep it, keep $new, and say where.
  say "failed: could not move the new version into place, nor the old one back; Fini is at $old"
  printf '%s\n' "Fini could not be put back. Move $old to $target in the Finder." >"$failure"
  exit 1
fi
rm -rf "$old"
rm -rf "$staged"
say "installed $target"
if [ "$relaunch" = 1 ]; then /usr/bin/open "$target"; fi
exit 0
"#;

/// Everything the helper needs.
#[derive(Debug, Clone)]
pub struct SwapRequest {
    /// Fini's own process, which the helper waits out.
    pub pid: u32,
    /// The installed bundle being replaced.
    pub target: PathBuf,
    /// The verified bundle in the cache.
    pub staged: PathBuf,
    pub relaunch: bool,
    /// Where the script is written.
    pub script: PathBuf,
    /// Where the script logs.
    pub log: PathBuf,
    /// Where a failure is recorded for the next launch.
    pub failure: PathBuf,
}

/// Write the helper and start it, detached in its own process group so it
/// outlives Fini. Returns once it has started; it does not wait for it.
pub fn spawn_helper(req: &SwapRequest) -> std::io::Result<()> {
    if req.target.extension().is_none_or(|ext| ext != "app") || !req.staged.is_dir() {
        return Err(std::io::Error::other(format!(
            "refusing to swap {} for {}",
            req.target.display(),
            req.staged.display()
        )));
    }
    std::fs::write(&req.script, HELPER_SCRIPT)?;
    Command::new("/bin/sh")
        .arg(&req.script)
        .arg(req.pid.to_string())
        .arg(&req.target)
        .arg(&req.staged)
        .arg(if req.relaunch { "1" } else { "0" })
        .arg(&req.log)
        .arg(&req.failure)
        // The relaunch inherits the helper's environment through `open`. The
        // debug test variables must not ride along, or the relaunched copy
        // would stage and install the same zip again, forever.
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(drop)
}

/// Reopens Fini once it has exited, for when the swap helper could not
/// start. `$1` Fini's pid, `$2` the bundle, `$3` the opener
/// (`/usr/bin/open`; a test passes its own).
pub const RELAUNCH_SCRIPT: &str = r#"pid="$1"; bundle="$2"; opener="$3"
i=0
while kill -0 "$pid" 2>/dev/null; do
  i=$((i + 1))
  if [ "$i" -gt 600 ]; then exit 1; fi
  sleep 0.1
done
"$opener" -n "$bundle"
"#;

/// Reopen `bundle` after process `pid` exits, detached, so an update attempt
/// that cannot install never leaves Fini closed.
pub fn spawn_relaunch(pid: u32, bundle: &Path) -> std::io::Result<()> {
    Command::new("/bin/sh")
        .arg("-c")
        .arg(RELAUNCH_SCRIPT)
        .arg("fini-relaunch")
        .arg(pid.to_string())
        .arg(bundle)
        .arg("/usr/bin/open")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plt_14_the_bundle_is_found_from_its_executable() {
        assert_eq!(
            bundle_of(Path::new("/Applications/Fini.app/Contents/MacOS/Fini")),
            Some(PathBuf::from("/Applications/Fini.app"))
        );
        assert_eq!(bundle_of(Path::new("/repo/target/debug/Fini")), None);
    }

    #[test]
    fn plt_14_a_temp_folder_is_writable_and_the_root_is_not() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let app = dir.path().join("Fini.app");
        std::fs::create_dir(&app).unwrap_or_else(|e| panic!("{e}"));
        assert!(is_writable(&app));
        assert!(!is_writable(Path::new(
            "/System/Applications/Calculator.app"
        )));
    }

    // ── The helper script, run for real against temp folders ──────────

    /// A fake bundle holding one file saying which version it is.
    fn fake_app(at: &Path, version: &str) {
        std::fs::create_dir_all(at.join("Contents")).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(at.join("Contents/version"), version).unwrap_or_else(|e| panic!("{e}"));
    }

    fn version_of(app: &Path) -> String {
        std::fs::read_to_string(app.join("Contents/version")).unwrap_or_default()
    }

    /// A pid that has already exited.
    fn dead_pid() -> u32 {
        let mut child = Command::new("/usr/bin/true")
            .spawn()
            .unwrap_or_else(|e| panic!("{e}"));
        let pid = child.id();
        child.wait().unwrap_or_else(|e| panic!("{e}"));
        pid
    }

    fn run_helper(target: &Path, staged: &Path, log: &Path) -> bool {
        Command::new("/bin/sh")
            .arg("-c")
            .arg(HELPER_SCRIPT)
            .arg("helper")
            .arg(dead_pid().to_string())
            .arg(target)
            .arg(staged)
            .arg("0")
            .arg(log)
            .arg(log.with_file_name("failure"))
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    #[test]
    fn plt_14_the_helper_swaps_in_the_new_version_and_cleans_up() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let target = dir.path().join("Fini.app");
        let staged = dir.path().join("cache/Fini.app");
        let log = dir.path().join("update.log");
        fake_app(&target, "0.11.0");
        fake_app(&staged, "0.12.0");

        assert!(run_helper(&target, &staged, &log));
        assert_eq!(version_of(&target), "0.12.0");
        assert!(!dir.path().join("Fini.app.old").exists());
        assert!(!dir.path().join("Fini.app.new").exists());
        assert!(!staged.exists());
        let log = std::fs::read_to_string(&log).unwrap_or_default();
        assert!(log.contains("installed"), "{log}");
    }

    #[test]
    fn plt_14_a_failed_helper_leaves_the_installed_app_alone() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let target = dir.path().join("Fini.app");
        let log = dir.path().join("update.log");
        fake_app(&target, "0.11.0");

        let missing = dir.path().join("cache/Fini.app");
        assert!(!run_helper(&target, &missing, &log));
        assert_eq!(version_of(&target), "0.11.0");
        assert!(!dir.path().join("Fini.app.old").exists());
        let failure = std::fs::read_to_string(dir.path().join("failure")).unwrap_or_default();
        assert!(failure.contains("no staged app"), "recorded: {failure}");
        let log = std::fs::read_to_string(&log).unwrap_or_default();
        assert!(log.contains("installed app is unchanged"), "{log}");
    }

    #[test]
    fn plt_14_the_relaunch_waits_for_the_pid_then_opens_the_bundle() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let opened = dir.path().join("opened");
        let opener = dir.path().join("open");
        std::fs::write(
            &opener,
            format!("#!/bin/sh\nprintf '%s ' \"$@\" >'{}'\n", opened.display()),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        std::fs::set_permissions(&opener, std::fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("{e}"));
        let ok = Command::new("/bin/sh")
            .arg("-c")
            .arg(RELAUNCH_SCRIPT)
            .arg("relaunch")
            .arg(dead_pid().to_string())
            .arg("/Applications/Fini.app")
            .arg(&opener)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        assert!(ok);
        let args = std::fs::read_to_string(&opened).unwrap_or_default();
        assert_eq!(args.trim(), "-n /Applications/Fini.app");
    }

    #[test]
    fn plt_14_spawn_refuses_a_target_that_is_not_a_bundle() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let staged = dir.path().join("Fini.app");
        fake_app(&staged, "0.12.0");
        let req = SwapRequest {
            pid: dead_pid(),
            target: dir.path().join("Documents"),
            staged,
            relaunch: false,
            script: dir.path().join("apply.sh"),
            log: dir.path().join("update.log"),
            failure: dir.path().join("failure"),
        };
        assert!(spawn_helper(&req).is_err());
        assert!(!req.script.exists());
    }
}
