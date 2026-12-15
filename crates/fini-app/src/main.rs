//! Fini's entry point: load settings and the user keymap, then reopen the
//! saved windows (REQ-WIN-20) or one viewer.

use gpui::App;
use fini_app::app;
use fini_app::keymap::user::KeymapFile;
use fini_app::keymap::Platform;
use fini_app::settings::{self, Settings};
use fini_app::state::mailbox::Mailbox;
use fini_app::state::session::{self, Session};
use fini_app::views::main::model::{Shared, WindowModel};
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    gpui_platform::application().with_assets(fini_app::icons::Assets).run(|cx: &mut App| {
        // Design-conformance capture: the design's content, one window, no
        // accounts, Keychain or saved session; screenshot, then quit.
        if let Some(req) = fini_app::design_capture::CaptureRequest::from_env() {
            let mut settings = Settings::default();
            settings.theme = req.theme();
            let file = KeymapFile::new(fini_app::keymap::user::default_path(), Platform::current(), settings.preset());
            let mut shared = Shared::new(fini_app::design_capture::mailbox(&req.scene), file.keymap.clone());
            shared.settings = settings;
            shared.now_ms = fini_app::design_capture::NOW;
            shared.tz_offset_min = fini_app::design_capture::TZ;
            let shared = Rc::new(RefCell::new(shared));
            app::init(cx, shared.clone());
            fini_app::design_capture::run(cx, shared, req);
            return;
        }
        let dir = settings::support_dir();
        let settings = Settings::load(&dir);
        let file = KeymapFile::new(fini_app::keymap::user::default_path(), Platform::current(), settings.preset());
        // Empty until sync mirrors the configured accounts in (integration::mirror).
        // Demo mail belongs to tests and design captures only.
        let mut shared = Shared::new(Mailbox::default(), file.keymap.clone());
        let first_launch = settings.accounts.is_empty();
        shared.keymap_issues = file.issues.clone();
        shared.settings = settings;
        shared.live_clock = true;
        shared.tz_offset_min = fini_platform::clock::local_utc_offset_min();
        let shared = Rc::new(RefCell::new(shared));
        // Boot first: claims HumanCaller, takes writer.lock, starts sync (integration worker).
        let mut boot = fini_app::integration::runtime::boot(cx, shared.clone(), fini_app::integration::runtime::default_integration());
        // Compose: the HumanCaller for sends, the on-disk Outbox, the provider driver.
        fini_app::compose::boot(cx, &shared, boot.human.take());
        // A Google client JSON, when present, makes Add Account › Google go
        // straight to sign-in (REQ-PRV-03, D128).
        match fini_sync::use_google_client_file(&fini_app::accounts::google_client_file_candidates()) {
            Some(p) => eprintln!("fini: Google OAuth client from {}", p.display()),
            None => eprintln!("fini: no Google client file; Add Account asks for a client"),
        }
        // Accounts: Google, the Keychain, the browser and the encrypted store
        // under writer.lock; configured accounts reconnect (REQ-PRV-29).
        if let Some(c) = fini_app::accounts::production(boot.writer_lock.as_ref()) {
            // The store behind the reader (raw cache), the attachment strip and
            // sync's per-message hook (cache::on_sync), before any window opens.
            if let Some(store) = c.wipe.clone() {
                let desktop = std::sync::Arc::new(fini_app::attachments::desktop::MacDesktop);
                fini_app::storage::Storage::new(store, desktop, fini_app::storage::downloads_dir()).install(Some(&boot.hub));
            }
            let compose = fini_app::compose::engine(&shared);
            let settings = shared.borrow().settings.clone();
            fini_app::accounts::reconnect_all(&c, &settings, &boot.hub, &compose);
            fini_app::accounts::install(c);
        }
        Box::leak(Box::new(boot)); // holds writer.lock for the app's life
        app::init(cx, shared.clone());
        // Self-update from GitHub Releases, release builds only (REQ-PLT-14, D156).
        fini_app::update::start(cx, shared.clone());
        // Edit › Spelling and compose underlines: the system spell checker (REQ-MNU-20).
        fini_app::platform::spelling::install(std::sync::Arc::new(fini_platform::spelling::PlatformSpellCheck(fini_platform::host())));
        // Live settings: outside edits apply within 250 ms; shell-side changes are written back.
        fini_app::views::settings::init(cx);
        app::watch_keymap(cx, file);
        let saved = Session::load(&dir);
        if saved.windows.is_empty() {
            app::open_main(cx, WindowModel::new(shared, fini_app::state::layout::WindowKind::Viewer)).detach();
        } else {
            for w in saved.windows {
                let m = WindowModel::restore(shared.clone(), &w);
                app::open_main(cx, m).detach();
            }
        }
        let _ = session::view_key;
        // No accounts yet: the onboarding picker (10 "No accounts", D151).
        if first_launch {
            fini_app::views::settings::open_add_account(cx);
        }
        cx.activate(true);
    });
}
