//! The HTML renderer behind a Riffle API: Blitz, chosen by the S1 spike
//! (docs/spikes/html-rendering.md), drawing into an RGBA bitmap that the GPUI
//! reader paints as an image. Because the email is pixels in GPUI's own scene,
//! overlays draw above it and every key goes to GPUI (REQ-RDR-06, REQ-RDR-07).
//!
//! Blitz documents are not `Send`, so each open message lives on its own
//! render thread ([`RenderSession`]) and is driven over a channel. The first
//! layout must finish within [`RENDER_DEADLINE`] or the caller falls back to
//! the simplified renderer (REQ-RDR-08).

use crate::net::LocalNet;
use blitz_dom::DocumentConfig;
use blitz_html::HtmlDocument;
use blitz_traits::shell::{ColorScheme, Viewport};
use html5ever::local_name;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

/// A render slower than this falls back to the simplified view (REQ-RDR-08).
pub const RENDER_DEADLINE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    Light,
    Dark,
}

/// Everything a renderer needs. The HTML is already sanitised.
#[derive(Clone)]
pub struct RenderRequest {
    pub html: String,
    /// Layout width in logical px.
    pub width: u32,
    /// Device scale (2.0 on Retina).
    pub scale: f32,
    pub scheme: Scheme,
    /// Riffle's own CSS placed before the message's (theme colours for dark mode).
    pub theme_css: Option<String>,
    pub net: Arc<LocalNet>,
}

/// Premultiplied RGBA8 pixels.
#[derive(Debug, Clone)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Bitmap {
    /// Pixel at device coordinates.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }
}

/// A link found by hit-testing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkHit {
    pub href: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    Failed(String),
    TimedOut,
}

/// A laid-out message that can paint, hit-test links and give its text.
pub trait RenderedBody: Send {
    /// Content height in logical px: the card is sized to it, so there is no inner scroll.
    fn height(&self) -> f32;
    /// Paint the logical rectangle starting at `y` with height `h`.
    fn paint(&mut self, y: f32, h: f32) -> Result<Bitmap, RenderError>;
    /// The link under a logical point, if any: its href and visible text.
    fn link_at(&mut self, x: f32, y: f32) -> Option<LinkHit>;
    /// Body text in document order (accessibility, REQ-RDR-28).
    fn text(&mut self) -> String;
}

/// A rendering engine.
pub trait HtmlEngine: Send + Sync {
    fn render(&self, req: RenderRequest, deadline: Duration) -> Result<Box<dyn RenderedBody>, RenderError>;
}

/// Blitz on the CPU rasteriser (vello_cpu).
#[derive(Debug, Default, Clone, Copy)]
pub struct BlitzEngine;

enum Cmd {
    Paint(f32, f32, mpsc::Sender<Result<Bitmap, RenderError>>),
    Link(f32, f32, mpsc::Sender<Option<LinkHit>>),
    Text(mpsc::Sender<String>),
}

/// A message open in Blitz, owned by its render thread.
pub struct RenderSession {
    tx: mpsc::Sender<Cmd>,
    height: f32,
}

impl HtmlEngine for BlitzEngine {
    fn render(&self, req: RenderRequest, deadline: Duration) -> Result<Box<dyn RenderedBody>, RenderError> {
        let (ready_tx, ready_rx) = mpsc::channel::<Result<f32, RenderError>>();
        let (tx, rx) = mpsc::channel::<Cmd>();
        std::thread::Builder::new()
            .name("riffle-render".into())
            .spawn(move || run(req, ready_tx, rx))
            .map_err(|e| RenderError::Failed(e.to_string()))?;
        match ready_rx.recv_timeout(deadline) {
            Ok(Ok(height)) => Ok(Box::new(RenderSession { tx, height })),
            Ok(Err(e)) => Err(e),
            Err(mpsc::RecvTimeoutError::Timeout) => Err(RenderError::TimedOut),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(RenderError::Failed("render thread ended".into())),
        }
    }
}

fn document_html(req: &RenderRequest) -> String {
    let mut s = String::from("<!DOCTYPE html><html><head><meta charset=\"utf-8\">");
    if let Some(css) = &req.theme_css {
        s.push_str("<style>");
        s.push_str(css);
        s.push_str("</style>");
    }
    s.push_str("<style>body{margin:8px;overflow-wrap:anywhere}</style></head><body>");
    s.push_str(&req.html);
    s.push_str("</body></html>");
    s
}

fn run(req: RenderRequest, ready: mpsc::Sender<Result<f32, RenderError>>, rx: mpsc::Receiver<Cmd>) {
    let scale = req.scale;
    let width = req.width;
    let html = document_html(&req);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let cfg = DocumentConfig {
            viewport: Some(Viewport::new(
                (width as f32 * scale) as u32,
                (600.0 * scale) as u32,
                scale,
                match req.scheme {
                    Scheme::Light => ColorScheme::Light,
                    Scheme::Dark => ColorScheme::Dark,
                },
            )),
            net_provider: Some(req.net.clone()),
            ..Default::default()
        };
        let mut doc = HtmlDocument::from_html(&html, cfg).into_inner();
        doc.resolve_at_time_origin();
        // Resources answered during parsing are applied on the next pass.
        doc.resolve_at_time_origin();
        doc
    }));
    let mut doc = match result {
        Ok(d) => d,
        Err(_) => {
            let _ = ready.send(Err(RenderError::Failed("renderer panicked".into())));
            return;
        }
    };
    let height = doc.root_element().final_layout().size.height / scale;
    if ready.send(Ok(height)).is_err() {
        return;
    }
    while let Ok(cmd) = rx.recv() {
        match cmd {
            Cmd::Paint(y, h, reply) => {
                let pw = (width as f32 * scale).ceil() as u32;
                let ph = (h * scale).ceil().max(1.0) as u32;
                let yoff = (y * scale).max(0.0) as u32;
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    anyrender::render_to_buffer::<anyrender_vello_cpu::VelloCpuImageRenderer, _>(
                        |s| blitz_paint::paint_scene(s, &mut doc, scale as f64, pw, ph, 0, yoff),
                        pw,
                        ph,
                    )
                }))
                .map(|rgba| Bitmap { width: pw, height: ph, rgba })
                .map_err(|_| RenderError::Failed("paint panicked".into()));
                let _ = reply.send(r);
            }
            Cmd::Link(x, y, reply) => {
                let mut found = None;
                if let Some(hit) = doc.hit(x * scale, y * scale) {
                    let mut id = Some(hit.node_id);
                    while let Some(n) = id.and_then(|i| doc.get_node(i)) {
                        if n.data.is_element_with_tag_name(&local_name!("a")) {
                            if let Some(href) = n.attr(local_name!("href")) {
                                let mut text = String::new();
                                text_in_order(&doc, n.id, &mut text);
                                found = Some(LinkHit { href: href.to_string(), text: text.trim().to_string() });
                            }
                            break;
                        }
                        id = n.parent;
                    }
                }
                let _ = reply.send(found);
            }
            Cmd::Text(reply) => {
                let mut out = String::new();
                text_in_order(&doc, doc.root_element().id, &mut out);
                let _ = reply.send(out.split_whitespace().collect::<Vec<_>>().join(" "));
            }
        }
    }
}

impl RenderedBody for RenderSession {
    fn height(&self) -> f32 {
        self.height
    }

    fn paint(&mut self, y: f32, h: f32) -> Result<Bitmap, RenderError> {
        let (tx, rx) = mpsc::channel();
        self.tx.send(Cmd::Paint(y, h, tx)).map_err(|_| RenderError::Failed("render thread gone".into()))?;
        rx.recv().map_err(|_| RenderError::Failed("render thread gone".into()))?
    }

    fn link_at(&mut self, x: f32, y: f32) -> Option<LinkHit> {
        let (tx, rx) = mpsc::channel();
        self.tx.send(Cmd::Link(x, y, tx)).ok()?;
        rx.recv().ok()?
    }

    fn text(&mut self) -> String {
        let (tx, rx) = mpsc::channel();
        if self.tx.send(Cmd::Text(tx)).is_err() {
            return String::new();
        }
        rx.recv().unwrap_or_default()
    }
}

/// Text nodes in document order, skipping `style`, `script` and `head`.
fn text_in_order(doc: &blitz_dom::BaseDocument, id: blitz_dom::NodeId, out: &mut String) {
    let Some(n) = doc.get_node(id) else { return };
    if n.data.is_element_with_tag_name(&local_name!("style"))
        || n.data.is_element_with_tag_name(&local_name!("script"))
        || n.data.is_element_with_tag_name(&local_name!("head"))
    {
        return;
    }
    if let Some(t) = n.text_data() {
        out.push_str(&t.content);
        out.push(' ');
    }
    for c in n.children.iter() {
        text_in_order(doc, *c, out);
    }
}
