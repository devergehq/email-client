//! The app's one async executor, and startup.
//!
//! riffle-sync and the providers run on tokio (reqwest), so the app owns one
//! tokio runtime for its whole life. Everything that does provider I/O —
//! sync, compose's provider writes and send release — goes through
//! [`spawn`]. GPUI's own executors stay for UI timers.

use super::engine::{Hub, Integration};
use super::mirror::mirror;
use crate::views::main::model::SharedRef;
use riffle_core::caller::HumanCaller;
use riffle_triage::Triage;
use std::cell::RefCell;
use std::future::Future;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

/// The app's tokio runtime (two worker threads), started on first use.
pub fn runtime() -> &'static tokio::runtime::Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("riffle-io")
            .enable_all()
            .build()
            .expect("tokio runtime")
    })
}

/// Run a future on the app's executor. Use this for any provider I/O.
pub fn spawn<F>(f: F) -> tokio::task::JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    runtime().spawn(f)
}

thread_local! {
    static HUB: RefCell<Option<Arc<Hub>>> = const { RefCell::new(None) };
}

/// Make `hub` the one the inbox area drives on this (the UI) thread. Until a
/// hub is installed the inbox area leaves the shell's own handling alone.
pub fn install(hub: Arc<Hub>) {
    HUB.with(|h| *h.borrow_mut() = Some(hub));
}

pub fn uninstall() {
    HUB.with(|h| *h.borrow_mut() = None);
}

/// The installed hub, if the integration is running.
pub fn hub() -> Option<Arc<Hub>> {
    HUB.with(|h| h.borrow().clone())
}

/// Mirror the hub into the shared mailbox if it changed since `seen`.
/// Returns the generation mirrored.
pub fn mirror_if_changed(hub: &Hub, shared: &SharedRef, seen: u64) -> u64 {
    let g = hub.generation();
    if g != seen && !hub.triage.lock().unwrap().inbox.accounts.is_empty() {
        mirror(hub, &mut shared.borrow_mut().mailbox);
    }
    g
}

/// What startup produced. Keep it alive for the life of the app.
pub struct Boot {
    pub hub: Arc<Hub>,
    /// The process's one `HumanCaller` (D119), for the UI's send path.
    /// Hand it to the composer: `crate::compose::install_human(boot.human.take())`.
    pub human: Option<HumanCaller>,
    /// `writer.lock` (D85): held while the app runs, so `riffle-sendd` stands down.
    pub writer_lock: Option<riffle_platform::lock::WriterLock>,
    /// Whether this launch came from the login item (launch hidden).
    pub login_launch: bool,
}

/// Claim the `HumanCaller` (D119). Call before any other code runs; a second
/// claim anywhere in the process gets `None`.
pub fn claim_human() -> Option<HumanCaller> {
    HumanCaller::claim()
}

/// Start the integration: claim `HumanCaller`, run riffle-platform's startup
/// hooks (logging, the writer lock, the Dock badge, the launch mode), start
/// the sync loop on the runtime and mirror its model into `shared` on the UI
/// thread. `integration` carries the accounts; pass
/// `Integration::new(Triage::with_defaults())` when there are none yet.
pub fn boot(cx: &mut gpui::App, shared: SharedRef, integration: Integration) -> Boot {
    let human = claim_human();
    let platform = riffle_platform::host();
    if let Some(dir) = riffle_platform::log::default_dir() {
        let _ = riffle_platform::log::init(&dir);
    }
    let store_dir = crate::settings::support_dir();
    let _ = std::fs::create_dir_all(&store_dir);
    let writer_lock = riffle_platform::lock::WriterLock::try_acquire(&store_dir).ok().flatten();
    let login_launch = matches!(riffle_platform::login::launch_mode(platform.as_ref()), riffle_platform::login::LaunchMode::Hidden);
    let hub = integration.hub.clone();
    *hub.badge.lock().unwrap() = Some(riffle_platform::badge::BadgeController::for_platform(
        &riffle_platform::badge::BadgeController::DEFAULT_CLASSES,
        platform,
    ));
    hub.update_badge();
    install(hub.clone());
    start(integration);
    let ui_hub = hub.clone();
    cx.spawn(async move |cx| {
        let mut seen = 0;
        loop {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            let g = mirror_if_changed(&ui_hub, &shared, seen);
            if g != seen {
                seen = g;
                cx.update(|cx| cx.refresh_windows());
            }
        }
    })
    .detach();
    Boot { hub, human, writer_lock, login_launch }
}

/// Run the sync loop: one tick a second (each account syncs on its own
/// 30/60 s schedule inside `tick`; the queue drains every second).
pub fn start(mut integration: Integration) -> tokio::task::JoinHandle<()> {
    spawn(async move {
        loop {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
            integration.tick(now).await;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    })
}

/// Default triage engine for a fresh profile.
pub fn default_integration() -> Integration {
    Integration::new(Triage::with_defaults())
}
