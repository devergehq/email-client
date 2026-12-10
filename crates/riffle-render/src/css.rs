//! CSS rewriting for `<style>` elements and `style` attributes.
//!
//! Every `url()`, `@import` and `@font-face` source is either kept as a local
//! reference (raster `data:` image, `cid:` part) or replaced by a
//! `riffle-blocked:` reference that only the remote-content policy can resolve
//! (04 "Always: sanitise first"; REQ-SEC-08). Script-bearing CSS
//! (`expression()`, `behavior`, `-moz-binding`, `javascript:`) is removed.

use crate::resources::{Collector, ResourceKind};

/// Is this a `data:` URL of an allowed raster image type?
pub fn is_raster_data_url(url: &str) -> bool {
    let u = url.trim().to_ascii_lowercase();
    ["data:image/png", "data:image/jpeg", "data:image/jpg", "data:image/gif", "data:image/webp"]
        .iter()
        .any(|p| u.starts_with(p) && matches!(u.as_bytes().get(p.len()), Some(b';') | Some(b',')))
}

/// What a URL found in CSS or an attribute becomes.
pub enum UrlFate {
    Keep(String),
    Drop,
}

/// Decide a resource URL's replacement, recording remote ones.
pub fn rewrite_url(url: &str, kind: ResourceKind, c: &mut Collector, hidden: bool, size: Option<(Option<f32>, Option<f32>)>) -> UrlFate {
    let u = url.trim().trim_matches(['"', '\'']).trim();
    let lower = u.to_ascii_lowercase();
    if lower.is_empty() {
        return UrlFate::Drop;
    }
    if lower.starts_with("data:") {
        return if is_raster_data_url(u) { UrlFate::Keep(u.to_string()) } else { UrlFate::Drop };
    }
    if let Some(cid) = lower.strip_prefix("cid:") {
        let _ = cid;
        let id = u[4..].trim_start_matches('<').trim_end_matches('>');
        c.cids.push(id.to_string());
        return UrlFate::Keep(format!("riffle-cid:{}", percent(id)));
    }
    if lower.starts_with("javascript:") || lower.starts_with("vbscript:") || lower.starts_with("riffle-") {
        return UrlFate::Drop;
    }
    // Everything else (http, https, protocol-relative, relative, other schemes) is remote.
    let id = c.add(u, kind, hidden, size);
    UrlFate::Keep(format!("riffle-blocked:{id}"))
}

fn percent(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~@$".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// Rewrite a style sheet or a declaration list.
pub fn rewrite_css(css: &str, c: &mut Collector, hidden: bool) -> String {
    let css = strip_comments(css);
    let css = remove_at_rules(&css, c);
    let css = rewrite_urls(&css, c, hidden);
    strip_dangerous(&css)
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(a) = rest.find("/*") {
        out.push_str(&rest[..a]);
        match rest[a + 2..].find("*/") {
            Some(b) => rest = &rest[a + 2 + b + 2..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Remove `@import …;` and `@font-face {…}` (recording them), keep everything else.
fn remove_at_rules(css: &str, c: &mut Collector) -> String {
    let mut out = String::with_capacity(css.len());
    let bytes = css.as_bytes();
    let mut i = 0;
    while i < css.len() {
        if bytes[i] == b'@' {
            let rest = &css[i..];
            let lower = rest[..rest.len().min(12)].to_ascii_lowercase();
            if lower.starts_with("@import") {
                let end = rest.find(';').map(|e| e + 1).unwrap_or(rest.len());
                let stmt = &rest[7..end];
                let target = extract_import_target(stmt);
                c.add(&target, ResourceKind::CssImport, false, None);
                i += end;
                continue;
            }
            if lower.starts_with("@font-face") {
                let end = match_block_end(rest).unwrap_or(rest.len());
                let block = &rest[..end];
                for u in find_urls(block) {
                    if !u.trim().to_ascii_lowercase().starts_with("data:") {
                        c.add(&u, ResourceKind::FontFace, false, None);
                    }
                }
                i += end;
                continue;
            }
        }
        let ch = css[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn extract_import_target(stmt: &str) -> String {
    let s = stmt.trim().trim_end_matches(';').trim();
    if let Some(u) = find_urls(s).into_iter().next() {
        return u;
    }
    s.split_whitespace().next().unwrap_or("").trim_matches(['"', '\'']).to_string()
}

fn match_block_end(s: &str) -> Option<usize> {
    let open = s.find('{')?;
    let mut depth = 0;
    for (i, ch) in s[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + i + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// Every `url(...)` argument in `s`.
pub fn find_urls(s: &str) -> Vec<String> {
    let lower = s.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(a) = lower[from..].find("url(") {
        let start = from + a + 4;
        let Some(b) = s[start..].find(')') else { break };
        out.push(s[start..start + b].trim().trim_matches(['"', '\'']).to_string());
        from = start + b + 1;
    }
    out
}

fn rewrite_urls(css: &str, c: &mut Collector, hidden: bool) -> String {
    let lower = css.to_ascii_lowercase();
    let mut out = String::with_capacity(css.len());
    let mut from = 0;
    while let Some(a) = lower[from..].find("url(") {
        let start = from + a;
        let arg_start = start + 4;
        let Some(b) = css[arg_start..].find(')') else { break };
        out.push_str(&css[from..start]);
        let arg = &css[arg_start..arg_start + b];
        match rewrite_url(arg, ResourceKind::CssUrl, c, hidden, None) {
            UrlFate::Keep(u) => {
                out.push_str("url(\"");
                out.push_str(&u.replace('"', "%22"));
                out.push_str("\")");
            }
            UrlFate::Drop => out.push_str("none"),
        }
        from = arg_start + b + 1;
    }
    out.push_str(&css[from..]);
    out
}

fn strip_dangerous(css: &str) -> String {
    // Remove declarations that carry script or bindings. Works on `;`/`{`/`}`-separated pieces.
    let mut out = String::with_capacity(css.len());
    let mut piece = String::new();
    let flush = |piece: &mut String, out: &mut String| {
        let l = piece.to_ascii_lowercase();
        let bad = l.contains("expression(")
            || l.contains("javascript:")
            || l.contains("vbscript:")
            || l.contains("-moz-binding")
            || l.trim_start().starts_with("behavior")
            || l.contains(" behavior")
            || l.contains(";behavior");
        if !bad {
            out.push_str(piece);
        }
        piece.clear();
    };
    for ch in css.chars() {
        match ch {
            ';' | '{' | '}' => {
                piece.push(ch);
                if ch == ';' {
                    flush(&mut piece, &mut out);
                } else {
                    out.push_str(&std::mem::take(&mut piece));
                }
            }
            _ => piece.push(ch),
        }
    }
    flush(&mut piece, &mut out);
    out
}

/// Inline `style` facts the tracker rule needs: hidden, and declared px size.
pub struct InlineStyle {
    pub hidden: bool,
    pub width: Option<f32>,
    pub height: Option<f32>,
}

/// Read the properties the tracker rule uses from a `style` attribute.
pub fn inline_style_facts(style: &str) -> InlineStyle {
    let mut f = InlineStyle {
        hidden: false,
        width: None,
        height: None,
    };
    for decl in style.split(';') {
        let Some((k, v)) = decl.split_once(':') else { continue };
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim().trim_end_matches("!important").trim().to_ascii_lowercase();
        match k.as_str() {
            "display" if v == "none" => f.hidden = true,
            "visibility" if v == "hidden" => f.hidden = true,
            "opacity" if v.parse::<f32>().is_ok_and(|o| o == 0.0) => f.hidden = true,
            "max-height" | "max-width" if px(&v).is_some_and(|p| p == 0.0) || v == "0" => f.hidden = true,
            "width" => f.width = px(&v),
            "height" => f.height = px(&v),
            _ => {}
        }
    }
    f
}

/// A length in px (`2px`, or a bare `0`).
pub fn px(v: &str) -> Option<f32> {
    let v = v.trim();
    if let Some(n) = v.strip_suffix("px") {
        return n.trim().parse().ok();
    }
    if v == "0" {
        return Some(0.0);
    }
    None
}

/// The encoded form of a Content-ID as it appears after `riffle-cid:`.
pub fn rewrite_cid_key(cid: &str) -> String {
    percent(cid)
}
