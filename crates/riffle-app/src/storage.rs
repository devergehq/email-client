//! The encrypted store behind the reader and the attachment strip.
//!
//! At launch, once the store is open, [`Storage::install`]:
//! - gives sync a hook that seals each new message's raw source into the
//!   encrypted raw cache and records its attachments (`cache::on_sync`);
//! - points the reader at a [`StoreBodySource`] (raw cache, then the store's
//!   body blob; the DKIM/DMARC verdict sync recorded);
//! - gives every new window's `AttachmentsArea` its services (the cache and
//!   a hand-off with its own decrypt directory).

use crate::attachments::cache::{self, Cache};
use crate::attachments::handoff::Handoff;
use crate::attachments::Services;
use crate::integration::engine::{Hub, SyncHook, SyncedMessage};
use crate::reader::BodySource;
use crate::search::source::ProviderSource;
use riffle_core::ids::MessageId;
use riffle_mime::localauth::LocalAuthResult;
use riffle_render::rawcache::RawSourceCache;
use riffle_store::decrypt::DecryptDir;
use riffle_store::Store;
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// The open store and what the app builds on it.
#[derive(Clone)]
pub struct Storage {
    pub store: Arc<Store>,
    pub raw: Arc<RawSourceCache>,
    /// Attachment cache shared by sync (`on_sync`).
    pub cache: Arc<Cache>,
    /// `Caches/Riffle/decrypt`, wiped once at launch.
    pub decrypt: PathBuf,
    pub downloads: PathBuf,
    pub desktop: Arc<dyn crate::attachments::desktop::Desktop>,
}

impl Storage {
    pub fn new(store: Arc<Store>, desktop: Arc<dyn crate::attachments::desktop::Desktop>, downloads: PathBuf) -> Storage {
        let cache_dir = store.paths().cache_dir.clone();
        let raw = Arc::new(RawSourceCache::new(cache_dir.join("raw"), &store.raw_source_key()));
        let decrypt = cache_dir.join("decrypt");
        // Crash recovery: nothing a previous session decrypted survives launch.
        let _ = DecryptDir::start_session(&decrypt);
        Storage { cache: Arc::new(Cache::new(store.clone(), cache::DEFAULT_CAP)), store, raw, decrypt, downloads, desktop }
    }

    /// The hook sync calls for each newly fetched message.
    pub fn sync_hook(&self) -> SyncHook {
        let (raw, cache) = (self.raw.clone(), self.cache.clone());
        Arc::new(move |m: SyncedMessage| {
            let (raw, cache) = (raw.clone(), cache.clone());
            Box::pin(async move {
                if let Some(bytes) = &m.raw {
                    if let Err(e) = raw.put(&m.message, bytes) {
                        eprintln!("riffle: raw cache: {e}");
                    }
                }
                let src = ProviderSource::new(m.account.clone(), m.provider.clone());
                if let Err(e) = cache::on_sync(&src, &cache, &m.account, &m.message, m.now_ms).await {
                    eprintln!("riffle: attachments on sync: {e}");
                }
            })
        })
    }

    /// Services for one window's attachment area.
    pub fn services(&self) -> Option<Services> {
        static WINDOW: AtomicUsize = AtomicUsize::new(0);
        let n = WINDOW.fetch_add(1, Ordering::Relaxed);
        let dir = DecryptDir::start_session(self.decrypt.join(format!("w{n}"))).ok()?;
        let desktop: Box<dyn crate::attachments::desktop::Desktop> = Box::new(SharedDesktop(self.desktop.clone()));
        Some(Services { cache: Cache::new(self.store.clone(), self.cache.cap), handoff: Handoff::new(dir, desktop, self.downloads.clone()) })
    }

    /// Wire the store into sync, the reader and new windows.
    pub fn install(&self, hub: Option<&Arc<Hub>>) {
        if let Some(h) = hub {
            *h.sync_hook.lock().unwrap() = Some(self.sync_hook());
        }
        let src = StoreBodySource { raw: self.raw.clone(), store: self.store.clone(), hub: hub.cloned() };
        crate::reader::configure(|r| r.source = Box::new(src));
        INSTALLED.with(|s| *s.borrow_mut() = Some(self.clone()));
    }
}

thread_local! {
    static INSTALLED: RefCell<Option<Storage>> = const { RefCell::new(None) };
}

/// The installed storage, if the store is open (UI thread).
pub fn installed() -> Option<Storage> {
    INSTALLED.with(|s| s.borrow().clone())
}

/// Forget the installed storage (tests).
pub fn uninstall() {
    INSTALLED.with(|s| *s.borrow_mut() = None);
}

/// `~/Downloads`.
pub fn downloads_dir() -> PathBuf {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Downloads")).unwrap_or_else(std::env::temp_dir)
}

struct SharedDesktop(Arc<dyn crate::attachments::desktop::Desktop>);

impl crate::attachments::desktop::Desktop for SharedDesktop {
    fn open(&self, path: &std::path::Path) -> Result<(), String> {
        self.0.open(path)
    }
    fn open_url(&self, url: &str) {
        self.0.open_url(url)
    }
    fn open_with(&self, path: &std::path::Path, app: &str) -> Result<(), String> {
        self.0.open_with(path, app)
    }
    fn apps_for(&self, path: &std::path::Path) -> Vec<String> {
        self.0.apps_for(path)
    }
    fn reveal(&self, path: &std::path::Path) {
        self.0.reveal(path)
    }
    fn copy_file_url(&self, path: &std::path::Path) {
        self.0.copy_file_url(path)
    }
    fn quick_look(&self, items: &[PathBuf], start: usize) {
        self.0.quick_look(items, start)
    }
}

/// The reader's bodies from the store: the sealed raw source sync cached,
/// then the store's body blob; the DKIM/DMARC result sync recorded.
pub struct StoreBodySource {
    pub raw: Arc<RawSourceCache>,
    pub store: Arc<Store>,
    pub hub: Option<Arc<Hub>>,
}

impl BodySource for StoreBodySource {
    fn raw(&self, id: &MessageId) -> Option<Vec<u8>> {
        self.raw.get(id.as_str()).ok().flatten()
    }
    fn local_auth(&self, id: &MessageId) -> LocalAuthResult {
        self.hub.as_ref().and_then(|h| h.local_auth.lock().unwrap().get(id).cloned()).unwrap_or_default()
    }
    /// The facts of the message in its own account (the reader passes it).
    fn facts_for(&self, account: &riffle_core::ids::AccountId, id: &MessageId) -> riffle_mime::metadata::ProviderFacts {
        crate::reader::source::store_facts(&self.store, account, id)
    }
}
