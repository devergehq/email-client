//! Riffle's entry point: load settings and the user keymap, then reopen the
//! saved windows (REQ-WIN-20) or one viewer.

use gpui::App;
use riffle_app::app;
use riffle_app::keymap::user::KeymapFile;
use riffle_app::keymap::Platform;
use riffle_app::settings::{self, Settings};
use riffle_app::state::fixture;
use riffle_app::state::session::{self, Session};
use riffle_app::views::main::model::{Shared, WindowModel};
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    gpui_platform::application().with_assets(riffle_app::icons::Assets).run(|cx: &mut App| {
        // Design-conformance capture: the design's content, one window, no
        // accounts, Keychain or saved session; screenshot, then quit.
        if let Some(req) = riffle_app::design_capture::CaptureRequest::from_env() {
            let mut settings = Settings::default();
            settings.theme = req.theme();
            let file = KeymapFile::new(riffle_app::keymap::user::default_path(), Platform::current(), settings.preset());
            let mut shared = Shared::new(riffle_app::design_capture::mailbox(&req.scene), file.keymap.clone());
            shared.settings = settings;
            shared.now_ms = riffle_app::design_capture::NOW;
            shared.tz_offset_min = riffle_app::design_capture::TZ;
            let shared = Rc::new(RefCell::new(shared));
            app::init(cx, shared.clone());
            riffle_app::design_capture::run(cx, shared, req);
            return;
        }
        let dir = settings::support_dir();
        let settings = Settings::load(&dir);
        let file = KeymapFile::new(riffle_app::keymap::user::default_path(), Platform::current(), settings.preset());
        let mut shared = Shared::new(fixture::demo(), file.keymap.clone());
        shared.keymap_issues = file.issues.clone();
        shared.settings = settings;
        shared.live_clock = true;
        shared.tz_offset_min = riffle_platform::clock::local_utc_offset_min();
        let shared = Rc::new(RefCell::new(shared));
        // Boot first: claims HumanCaller, takes writer.lock, starts sync (integration worker).
        let mut boot = riffle_app::integration::runtime::boot(cx, shared.clone(), riffle_app::integration::runtime::default_integration());
        // Compose: the HumanCaller for sends, the on-disk Outbox, the provider driver.
        riffle_app::compose::boot(cx, &shared, boot.human.take());
        // A Google client JSON, when present, makes Add Account › Google go
        // straight to sign-in (REQ-PRV-03, D128).
        match riffle_sync::use_google_client_file(&riffle_app::accounts::google_client_file_candidates()) {
            Some(p) => eprintln!("riffle: Google OAuth client from {}", p.display()),
            None => eprintln!("riffle: no Google client file; Add Account asks for a client"),
        }
        // Accounts: Google, the Keychain, the browser and the encrypted store
        // under writer.lock; configured accounts reconnect (REQ-PRV-29).
        if let Some(c) = riffle_app::accounts::production(boot.writer_lock.as_ref()) {
            // The store behind the reader (raw cache), the attachment strip and
            // sync's per-message hook (cache::on_sync), before any window opens.
            if let Some(store) = c.wipe.clone() {
                let desktop = std::sync::Arc::new(riffle_app::attachments::desktop::MacDesktop);
                riffle_app::storage::Storage::new(store, desktop, riffle_app::storage::downloads_dir()).install(Some(&boot.hub));
            }
            let compose = riffle_app::compose::engine(&shared);
            let settings = shared.borrow().settings.clone();
            riffle_app::accounts::reconnect_all(&c, &settings, &boot.hub, &compose);
            riffle_app::accounts::install(c);
        }
        Box::leak(Box::new(boot)); // holds writer.lock for the app's life
        app::init(cx, shared.clone());
        // Edit › Spelling and compose underlines: the system spell checker (REQ-MNU-20).
        riffle_app::platform::spelling::install(std::sync::Arc::new(riffle_platform::spelling::PlatformSpellCheck(riffle_platform::host())));
        // Live settings: outside edits apply within 250 ms; shell-side changes are written back.
        riffle_app::views::settings::init(cx);
        app::watch_keymap(cx, file);
        let saved = Session::load(&dir);
        if saved.windows.is_empty() {
            app::open_main(cx, WindowModel::new(shared, riffle_app::state::layout::WindowKind::Viewer)).detach();
        } else {
            for w in saved.windows {
                let m = WindowModel::restore(shared.clone(), &w);
                app::open_main(cx, m).detach();
            }
        }
        let _ = session::view_key;
        cx.activate(true);
    });
}
