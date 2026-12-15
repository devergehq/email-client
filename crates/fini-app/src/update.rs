//! The app side of the self-updater (REQ-PLT-14, D156): the daily check, the banner, "Check
//! for Updates…", and the swap at quit. The checks, downloads and the swap helper live in
//! `fini_platform::update`.
//!
//! Flow: a release build checks a minute after launch and then daily (while
//! `general.auto_update` is on). A verified update is staged in the cache and a banner says
//! it installs when Fini quits. At quit, unless compose holds unsaved text or the outbox
//! holds mail (`may_install`), a detached helper swaps the new app in after Fini exits. A
//! failed swap leaves the installed app and is reported at the next launch.

use std::path::PathBuf;

use fini_platform::update::{self, check, release::Version, InstallBlockers, InstallDecision};
use gpui::{App, AsyncApp};

use crate::state::mailbox::View;
use crate::views::main::model::SharedRef;
use crate::views::main::MainView;

/// The result of the last check, shown by "Check for Updates…".
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Status {
    /// Not yet checked.
    #[default]
    Idle,
    /// This build does not update itself; the sentence says why.
    Off(String),
    UpToDate,
    /// A newer release is being published; the next check takes it.
    Publishing(String),
    /// The last check failed (network, or a download that failed verification).
    Failed(String),
    /// The previous install did not complete; the installed app is unchanged.
    InstallFailed(String),
}

/// A verified update in the cache, installed at quit.
#[derive(Clone, Debug, PartialEq)]
pub struct StagedUpdate {
    pub version: String,
    pub app: PathBuf,
}

/// The updater's state. The staged update is kept apart from the check status, so a check
/// in flight (or one that fails) never hides an update that is ready to install.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UpdateState {
    pub status: Status,
    pub staged: Option<StagedUpdate>,
    /// A check is running; a second one (daily or "Check for Updates…") does not start.
    pub checking: bool,
}

impl UpdateState {
    pub fn off(why: String) -> Self {
        UpdateState { status: Status::Off(why), ..Default::default() }
    }

    /// The banner over the mail, if any.
    pub fn banner(&self) -> Option<String> {
        if let Some(s) = &self.staged {
            return Some(format!("Fini {} is ready. It installs when you quit Fini.", s.version));
        }
        match &self.status {
            Status::InstallFailed(why) => Some(format!("The last update did not install ({why}). Fini will try again.")),
            _ => None,
        }
    }

    /// The toast "Check for Updates…" shows once its check returns.
    pub fn result_text(&self) -> String {
        if let Status::Off(why) = &self.status {
            return why.clone();
        }
        if let Some(s) = &self.staged {
            return format!("Fini {} is ready. It installs when you quit Fini.", s.version);
        }
        match &self.status {
            Status::Idle => "Checking for updates…".into(),
            Status::Off(why) => why.clone(),
            Status::UpToDate => format!("Fini {} is up to date.", env!("CARGO_PKG_VERSION")),
            Status::Publishing(v) => format!("Fini {v} is being published. Try again in a few minutes."),
            Status::Failed(why) => format!("Couldn't check for updates: {why}"),
            Status::InstallFailed(why) => format!("The last update did not install: {why}"),
        }
    }

    fn staged_version(&self) -> Option<Version> {
        self.staged.as_ref().and_then(|s| Version::parse(&s.version))
    }

    /// Apply a finished check's `outcome`. `still_there` says whether a path exists, so a
    /// staged update whose files have gone is dropped rather than installed.
    pub fn apply(&mut self, outcome: check::Outcome, still_there: impl Fn(&std::path::Path) -> bool) {
        self.checking = false;
        match outcome {
            check::Outcome::UpToDate => {
                self.status = Status::UpToDate;
                self.staged = None;
            }
            check::Outcome::AlreadyStaged => {}
            check::Outcome::Incomplete(v) => self.status = Status::Publishing(v.to_string()),
            check::Outcome::Staged(s) => {
                self.staged = Some(StagedUpdate { version: s.version.to_string(), app: s.app });
                self.status = Status::Idle;
            }
            check::Outcome::Failed(why) => self.status = Status::Failed(why),
        }
        if self.staged.as_ref().is_some_and(|s| !still_there(&s.app)) {
            self.staged = None;
        }
    }
}

/// What blocks installing now: a compose with unsaved changes (an engine composer not yet
/// saved, or any open compose with text in it), and mail not yet sent (every send the
/// compose engine holds: in its undo window, sending, queued or overdue).
pub fn blockers(cx: &App, shared: &SharedRef) -> InstallBlockers {
    let engine = crate::compose::engine(shared);
    let engine = engine.borrow();
    let mut compose_has_unsaved_changes = engine.composers.values().any(|c| c.dirty());
    for w in cx.windows() {
        if let Some(h) = w.downcast::<MainView>() {
            if let Ok(v) = h.read(cx) {
                if let Some(c) = &v.model.compose {
                    let d = &c.draft;
                    if !d.body.text.trim().is_empty() || !d.recipients.text.trim().is_empty() || !d.attachments.is_empty() {
                        compose_has_unsaved_changes = true;
                    }
                }
            }
        }
    }
    let outbox_len = engine.sends.len() + shared.borrow().mailbox.count(&View::Outbox, &[]);
    InstallBlockers { compose_has_unsaved_changes, outbox_len }
}

/// The bundle this process runs from.
fn running_bundle() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|exe| update::install::bundle_of(&exe))
}

/// Start the updater: report a failed install from last time, then check a minute after
/// launch and daily while `general.auto_update` is on. A build that does not update itself
/// records why, for "Check for Updates…".
pub fn start(cx: &mut App, shared: SharedRef) {
    let bundle = running_bundle();
    let writable = bundle.as_deref().is_some_and(update::install::is_writable);
    let team = fini_platform::identity::team_id();
    if let Err(off) = update::gate(update::channel(), team, Version::current(), bundle.as_deref(), writable) {
        // Installed with the quarantine flag (any update a 0.1.2-or-earlier helper
        // installed), macOS runs Fini translocated, where it cannot update. Clear the
        // flag on the real bundle and relaunch from it, once.
        #[cfg(target_os = "macos")]
        if matches!(off, update::Disabled::Location(update::install_location::Problem::Translocated)) {
            if let (Some(b), Some(team), Some(root)) = (bundle.as_deref(), team, check::cache_root()) {
                match update::install::translocated_original(b).ok_or_else(|| "macOS did not say where Fini was opened from".to_string()).and_then(|orig| {
                    update::install::recover_from_translocation(&orig, team, &root.join("untranslocate"), std::time::SystemTime::now())
                }) {
                    Ok(orig) => {
                        tracing::info!(from = %b.display(), to = %orig.display(), "update: leaving App Translocation, relaunching");
                        if std::process::Command::new("/usr/bin/open").arg("-n").arg(&orig).spawn().is_ok() {
                            cx.quit();
                            return;
                        }
                    }
                    Err(why) => {
                        tracing::warn!(%why, "update: could not leave App Translocation");
                        shared.borrow_mut().update = UpdateState::off(format!("{} ({why})", off.explain()));
                        return;
                    }
                }
            }
        }
        shared.borrow_mut().update = UpdateState::off(off.explain());
        return;
    }
    if let Some(why) = check::cache_root().and_then(|r| check::take_failure(&r)) {
        shared.borrow_mut().update.status = Status::InstallFailed(why);
    }
    install_at_quit(cx, shared.clone());
    cx.spawn(async move |cx| {
        cx.background_executor().timer(update::FIRST_CHECK_DELAY).await;
        loop {
            let auto = cx.update(|cx| crate::app::shared(cx).borrow().settings.general.auto_update);
            if auto {
                run_check(cx, None).await;
            }
            cx.background_executor().timer(update::CHECK_INTERVAL).await;
        }
    })
    .detach();
}

/// "Check for Updates…" (`fini.check_updates`): check now and report in `window`'s toast.
pub fn check_now(cx: &mut App, window: gpui::WindowHandle<MainView>) {
    let state = crate::app::shared(cx).borrow().update.clone();
    let toast = match &state.status {
        Status::Off(why) => why.clone(),
        _ => "Checking for updates…".into(),
    };
    let _ = window.update(cx, |v, _, cx| {
        v.model.toast = Some(toast);
        cx.notify();
    });
    if !matches!(state.status, Status::Off(_)) {
        cx.spawn(async move |cx| run_check(cx, Some(window)).await).detach();
    }
}

/// One check on a background thread; the result goes to the shared state, the banner, and
/// (for "Check for Updates…") the asking window's toast.
async fn run_check(cx: &mut AsyncApp, window: Option<gpui::WindowHandle<MainView>>) {
    let (Some(team), Some(current)) = (fini_platform::identity::team_id(), Version::current()) else { return };
    // One check at a time: a second request reports when the running one finishes.
    let staged = cx.update(|cx| {
        let shared = crate::app::shared(cx);
        let mut s = shared.borrow_mut();
        if s.update.checking {
            return Err(());
        }
        s.update.checking = true;
        Ok(s.update.staged_version())
    });
    let Ok(staged) = staged else { return };
    let outcome = cx.background_executor().spawn(async move { check::run(team, current, staged) }).await;
    cx.update(|cx| {
        let shared = crate::app::shared(cx);
        let text = {
            let mut s = shared.borrow_mut();
            s.update.apply(outcome, |p| p.is_dir());
            s.update.result_text()
        };
        // Asked for by name (Check for Updates…): answer in an alert, as Mac apps do.
        // A toast in one window's corner went unnoticed (Patrick's 0.1.2 report).
        if let Some(w) = window {
            let _ = w.update(cx, |_, window, cx| {
                let _ = window.prompt(gpui::PromptLevel::Info, &text, None, &["OK"], cx);
            });
        }
        cx.refresh_windows();
    });
}

/// At quit: swap in a staged update unless something blocks it.
fn install_at_quit(cx: &mut App, shared: SharedRef) {
    cx.on_app_quit(move |cx| {
        let staged = shared.borrow().update.staged.clone();
        if let Some(StagedUpdate { version, app }) = staged {
            let decision = update::may_install(blockers(cx, &shared));
            match decision {
                InstallDecision::Install => install(&app, &version),
                InstallDecision::Defer(why) => eprintln!("update: Fini {version} not installed at quit: {why}"),
            }
        }
        async {}
    })
    .detach();
}

fn install(staged: &std::path::Path, version: &str) {
    let (Some(target), Some(root), Some(team)) = (running_bundle(), check::cache_root(), fini_platform::identity::team_id()) else {
        return;
    };
    // The staged copy is checked again: the cache is user-writable.
    if let Err(why) = update::verify::codesign_verify(staged, &update::verify::requirement(team)) {
        check::record_failure(&root, &why);
        return;
    }
    let req = update::install::SwapRequest {
        pid: std::process::id(),
        target,
        staged: staged.to_path_buf(),
        relaunch: false,
        script: root.join("apply-update.sh"),
        log: root.join("update.log"),
        failure: root.join(check::FAILURE_FILE),
    };
    match update::install::spawn_helper(&req) {
        Ok(()) => eprintln!("update: installing Fini {version} after quit"),
        Err(e) => check::record_failure(&root, &format!("could not start the installer: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn staged(v: &str) -> check::Outcome {
        check::Outcome::Staged(check::Staged {
            version: Version::parse(v).unwrap(),
            app: PathBuf::from("/c/Fini.app"),
            release_url: String::new(),
        })
    }

    fn ready(v: &str) -> UpdateState {
        let mut s = UpdateState::default();
        s.apply(staged(v), |_| true);
        s
    }

    #[test]
    fn plt_14_a_staged_update_shows_the_install_at_quit_banner() {
        let s = ready("0.2.0");
        assert_eq!(s.staged, Some(StagedUpdate { version: "0.2.0".into(), app: PathBuf::from("/c/Fini.app") }));
        assert_eq!(s.banner().as_deref(), Some("Fini 0.2.0 is ready. It installs when you quit Fini."));
        assert_eq!(UpdateState::default().banner(), None);
    }

    #[test]
    fn plt_14_a_failed_or_running_check_keeps_an_update_already_staged() {
        let mut s = ready("0.2.0");
        s.checking = true;
        assert!(s.banner().is_some(), "the banner stays while a check runs");
        s.apply(check::Outcome::Failed("offline".into()), |_| true);
        assert!(s.staged.is_some() && !s.checking);
        assert_eq!(s.status, Status::Failed("offline".into()));
        s.apply(check::Outcome::AlreadyStaged, |_| true);
        assert!(s.staged.is_some());
    }

    #[test]
    fn plt_14_a_staged_update_whose_files_are_gone_is_dropped() {
        let mut s = ready("0.2.0");
        s.apply(check::Outcome::Failed("sha256 mismatch".into()), |_| false);
        assert_eq!(s.staged, None);
        assert_eq!(s.banner(), None);
    }

    #[test]
    fn plt_14_check_for_updates_reports_each_result() {
        let mut s = UpdateState::default();
        s.apply(check::Outcome::UpToDate, |_| true);
        assert!(s.result_text().ends_with("is up to date."));
        s.apply(check::Outcome::Incomplete(Version::parse("0.3.0").unwrap()), |_| true);
        assert_eq!(s.result_text(), "Fini 0.3.0 is being published. Try again in a few minutes.");
        assert_eq!(UpdateState::off("x".into()).result_text(), "x");
        let failed = UpdateState { status: Status::InstallFailed("disk full".into()), ..Default::default() };
        assert!(failed.banner().unwrap().contains("disk full"));
    }
}
