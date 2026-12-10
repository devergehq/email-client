//! Signatures (05 D3): the alias's HTML signature, sanitised like the reader,
//! and its plain-text form for the `text/plain` part (REQ-CMP-41/42).

/// The signature as it goes into the HTML part: through the reader's sanitiser.
pub fn sanitize(html: &str) -> String {
    riffle_render::sanitize::sanitize(html).html
}

fn entity(s: &str) -> Option<(char, usize)> {
    let end = s.find(';')?;
    if end > 10 {
        return None;
    }
    let name = &s[1..end];
    let c = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" | "#39" => '\'',
        "nbsp" => ' ',
        "mdash" => '—',
        "ndash" => '–',
        n if n.starts_with("#x") => char::from_u32(u32::from_str_radix(&n[2..], 16).ok()?)?,
        n if n.starts_with('#') => char::from_u32(n[1..].parse().ok()?)?,
        _ => return None,
    };
    Some((c, end + 1))
}

/// Decode the common HTML entities.
pub fn decode_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let c = s[i..].chars().next().unwrap();
        if c == '&' {
            if let Some((d, n)) = entity(&s[i..]) {
                out.push(d);
                i += n;
                continue;
            }
        }
        out.push(c);
        i += c.len_utf8();
    }
    out
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(p) = lower[from..].find(name) {
        let at = from + p;
        let before = lower[..at].chars().last().unwrap_or(' ');
        let rest = lower[at + name.len()..].trim_start();
        if before.is_whitespace() && rest.starts_with('=') {
            let off = tag.len() - rest.len() + 1;
            let v = tag[off..].trim_start();
            let (q, body) = match v.chars().next() {
                Some(q @ ('"' | '\'')) => (Some(q), &v[1..]),
                _ => (None, v),
            };
            let end = match q {
                Some(q) => body.find(q).unwrap_or(body.len()),
                None => body.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(body.len()),
            };
            return Some(decode_entities(&body[..end]));
        }
        from = at + name.len();
    }
    None
}

const BLOCKS: &[&str] = &["div", "p", "br", "tr", "li", "h1", "h2", "h3", "h4", "h5", "h6", "table", "blockquote", "ul", "ol", "hr"];

/// HTML to readable text (05 D3 "Plain part"): block elements and `<br>`
/// become line breaks, links become `text <url>`, images their `alt` text,
/// and no tag survives.
pub fn html_to_text(html: &str) -> String {
    let mut out = String::new();
    let mut link: Option<(String, usize)> = None;
    let mut skip = 0usize; // inside <style>/<script>
    let mut i = 0;
    while i < html.len() {
        let rest = &html[i..];
        if rest.starts_with('<') {
            let end = rest.find('>').map(|e| e + 1).unwrap_or(rest.len());
            let tag = &rest[1..end.saturating_sub(1)];
            let closing = tag.starts_with('/');
            let name: String = tag.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
            if name == "style" || name == "script" || name == "head" {
                if closing {
                    skip = skip.saturating_sub(1);
                } else if !tag.ends_with('/') {
                    skip += 1;
                }
            } else if skip == 0 {
                if BLOCKS.contains(&name.as_str()) && !out.ends_with('\n') && !out.is_empty() {
                    out.push('\n');
                }
                if name == "br" && out.ends_with('\n') && closing {
                    // </br>: nothing
                }
                if name == "a" && !closing {
                    link = attr(tag, "href").map(|h| (h, out.len()));
                } else if name == "a" && closing {
                    if let Some((href, start)) = link.take() {
                        let text = out[start..].trim().to_string();
                        let href_shown = href.trim_start_matches("mailto:");
                        if !href.is_empty() && text != href && text != href_shown {
                            out.push_str(&format!(" <{href_shown}>"));
                        }
                    }
                } else if name == "img" {
                    if let Some(alt) = attr(tag, "alt") {
                        out.push_str(&alt);
                    }
                }
            }
            i += end;
            continue;
        }
        let c = rest.chars().next().unwrap();
        if skip == 0 {
            if c == '&' {
                if let Some((d, n)) = entity(rest) {
                    out.push(d);
                    i += n;
                    continue;
                }
            }
            if c == '\n' || c == '\r' || c == '\t' {
                if !out.ends_with(' ') && !out.ends_with('\n') {
                    out.push(' ');
                }
            } else {
                out.push(c);
            }
        }
        i += c.len_utf8();
    }
    // Tidy: trim each line, collapse runs of blank lines.
    let mut lines: Vec<String> = vec![];
    for l in out.lines() {
        let l = l.trim().to_string();
        if l.is_empty() && lines.last().is_none_or(|p: &String| p.is_empty()) {
            continue;
        }
        lines.push(l);
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

/// Whether an alias signature is empty (nothing is inserted, REQ-CMP-42).
pub fn is_empty(html: Option<&str>) -> bool {
    html.is_none_or(|h| html_to_text(h).trim().is_empty() && !h.contains("<img"))
}
