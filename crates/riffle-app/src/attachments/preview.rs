//! HTML and SVG attachments are previewed by Riffle's own pipeline, never
//! Quick Look (REQ-ATT-36): the RDR sanitiser, the renderer with only the
//! local resource provider, remote content blocked with no "load" option, and
//! a type icon for a thumbnail.

use super::risk;
use base64::Engine as _;
use riffle_store::attachments::AttachmentRecord;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    QuickLook,
    /// Riffle's sanitised sheet.
    RiffleSheet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thumbnail {
    /// A Quick Look thumbnail.
    QuickLook,
    /// A type icon.
    TypeIcon,
}

pub fn is_markup(r: &AttachmentRecord) -> bool {
    let ext = risk::extension(&r.filename).unwrap_or_default();
    matches!(ext.as_str(), "html" | "htm" | "xhtml" | "svg" | "svgz")
        || matches!(r.declared_type.as_str(), "text/html" | "application/xhtml+xml" | "image/svg+xml")
        || matches!(r.sniffed_type.as_deref(), Some("text/html" | "image/svg+xml"))
}

pub fn route(r: &AttachmentRecord) -> Route {
    if is_markup(r) {
        Route::RiffleSheet
    } else {
        Route::QuickLook
    }
}

pub fn thumbnail(r: &AttachmentRecord) -> Thumbnail {
    if is_markup(r) || r.risk == riffle_store::attachments::Risk::Dangerous {
        Thumbnail::TypeIcon
    } else {
        Thumbnail::QuickLook
    }
}

/// The sanitised document the sheet renders. An SVG is shown as an image
/// from a `data:` URL after the sanitiser has seen it, so nothing inside it
/// can reach the network.
pub fn sheet_html(r: &AttachmentRecord, bytes: &[u8]) -> riffle_render::sanitize::Sanitized {
    let ext = risk::extension(&r.filename).unwrap_or_default();
    let text = String::from_utf8_lossy(bytes);
    if ext.starts_with("svg") || r.declared_type == "image/svg+xml" {
        // External references inside the SVG are stripped before it becomes an image.
        let cleaned = strip_external_refs(&text);
        let data = base64::engine::general_purpose::STANDARD.encode(cleaned.as_bytes());
        return riffle_render::sanitize::sanitize(&format!("<img alt=\"{}\" src=\"data:image/svg+xml;base64,{data}\">", r.filename));
    }
    riffle_render::sanitize::sanitize(&text)
}

/// Remove `href`/`xlink:href`/`url(...)` references that are not fragments.
fn strip_external_refs(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len());
    let lower = svg.to_ascii_lowercase();
    let mut i = 0;
    while i < svg.len() {
        let rest = &lower[i..];
        let hit = ["href=\"", "href='", "url("].iter().find(|p| rest.starts_with(**p));
        if let Some(p) = hit {
            let start = i + p.len();
            let close = if p.ends_with('(') { ')' } else { p.chars().last().unwrap() };
            let end = svg[start..].find(close).map(|e| start + e).unwrap_or(svg.len());
            let target = svg[start..end].trim_matches(|c| c == '"' || c == '\'');
            out.push_str(&svg[i..start]);
            if target.starts_with('#') {
                out.push_str(&svg[start..end]);
            }
            i = end;
        } else {
            let c = svg[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// Render the sheet: sanitised HTML through the renderer with only the local
/// resource provider (no fetched resources are ever provided, so remote
/// content stays blocked and there is no "load" option). Returns the laid-out
/// body and the provider, whose request log shows what was asked for.
pub fn render_sheet(
    r: &AttachmentRecord,
    bytes: &[u8],
    width: u32,
) -> Result<(Box<dyn riffle_render::render::RenderedBody>, std::sync::Arc<riffle_render::net::LocalNet>), riffle_render::render::RenderError> {
    use riffle_render::render::{BlitzEngine, HtmlEngine, RenderRequest, Scheme};
    let net = std::sync::Arc::new(riffle_render::net::LocalNet::new(Default::default()));
    let doc = sheet_html(r, bytes);
    let body = BlitzEngine.render(
        RenderRequest { html: doc.html, width, scale: 1.0, scheme: Scheme::Light, theme_css: None, net: net.clone() },
        std::time::Duration::from_secs(10),
    )?;
    Ok((body, net))
}
