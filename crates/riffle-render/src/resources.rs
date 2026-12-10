//! Remote resources found while sanitising, and the tracker rule's inputs (REQ-SEC-08, REQ-SEC-10, D67).

use serde::{Deserialize, Serialize};

/// The REQ-SEC-08 resource kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceKind {
    Image,
    CssUrl,
    CssImport,
    FontFace,
    LinkPrefetch,
    Stylesheet,
    Iframe,
    Video,
    Audio,
    Object,
}

impl ResourceKind {
    /// Kinds that Riffle can load when allowed. Frames, media, objects, prefetches
    /// and remote fonts are removed by the sanitiser and are never loaded.
    pub fn loadable(self) -> bool {
        matches!(self, Self::Image | Self::CssUrl)
    }
}

/// One remote reference, replaced in the HTML by `riffle-blocked:<id>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteResource {
    pub id: usize,
    pub url: String,
    pub kind: ResourceKind,
    /// Hidden by inline CSS on the element or an ancestor.
    pub hidden: bool,
    /// Declared width/height in px (attribute or inline style).
    pub declared_width: Option<f32>,
    pub declared_height: Option<f32>,
}

impl RemoteResource {
    pub fn host(&self) -> Option<String> {
        let u = if self.url.starts_with("//") { format!("https:{}", self.url) } else { self.url.clone() };
        url::Url::parse(&u).ok()?.host_str().map(|h| h.to_ascii_lowercase())
    }
}

/// Accumulates resources during the sanitiser walk.
#[derive(Debug, Default)]
pub struct Collector {
    pub resources: Vec<RemoteResource>,
    pub cids: Vec<String>,
}

impl Collector {
    pub fn add(&mut self, url: &str, kind: ResourceKind, hidden: bool, size: Option<(Option<f32>, Option<f32>)>) -> usize {
        let id = self.resources.len();
        let (w, h) = size.unwrap_or((None, None));
        self.resources.push(RemoteResource {
            id,
            url: url.trim().to_string(),
            kind,
            hidden,
            declared_width: w,
            declared_height: h,
        });
        id
    }
}
