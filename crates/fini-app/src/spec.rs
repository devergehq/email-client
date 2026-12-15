//! The spec tables the app is built from.
//!
//! 09 owns every key binding and command id (D29) and 11 owns the menu tree.
//! Rather than copy those tables into Rust, where they would drift, the app
//! embeds the two spec files at compile time and parses their tables. A spec
//! change therefore reaches the app on the next build, and the tests in
//! `keymap` and `menus` compare the parsed result with `keymap-check.py`.

pub const SPEC_09: &str = include_str!("../../../docs/spec/09-keyboard-commands.md");
pub const SPEC_11: &str = include_str!("../../../docs/spec/11-menus.md");

/// A markdown table: header cells and body rows (cells trimmed).
#[derive(Clone, Debug, Default)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn col(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|h| h == name)
    }
}

fn split_row(line: &str) -> Vec<String> {
    // Split on `|` that is not inside backticks.
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut in_code = false;
    for ch in inner.chars() {
        match ch {
            '`' => {
                in_code = !in_code;
                cur.push(ch);
            }
            '|' if !in_code => {
                cells.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

fn is_rule(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// Parse every table in `text`, in order.
pub fn tables(text: &str) -> Vec<Table> {
    let mut out = Vec::new();
    let mut cur: Option<Table> = None;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('|') {
            if is_rule(t) {
                continue;
            }
            match cur.as_mut() {
                None => cur = Some(Table { header: split_row(t), rows: vec![] }),
                Some(tab) => tab.rows.push(split_row(t)),
            }
        } else if let Some(tab) = cur.take() {
            out.push(tab);
        }
    }
    if let Some(tab) = cur {
        out.push(tab);
    }
    out
}

/// The single table inside a marked block of 09.
pub fn marked_table(text: &str, name: &str) -> Table {
    let begin = format!("<!-- {name}:begin -->");
    let end = format!("<!-- {name}:end -->");
    let start = text.find(&begin).unwrap_or_else(|| panic!("spec block {name} missing")) + begin.len();
    let stop = text[start..].find(&end).unwrap_or_else(|| panic!("spec block {name} unterminated")) + start;
    tables(&text[start..stop]).into_iter().next().unwrap_or_default()
}

/// The tables that sit under a `## heading` (until the next `## `), each with
/// the nearest preceding `###` sub-heading if any.
pub fn tables_under(text: &str, heading: &str) -> Vec<(Option<String>, Table)> {
    let mut out = Vec::new();
    let mut in_section = false;
    let mut sub: Option<String> = None;
    let mut buf = String::new();
    let flush = |buf: &mut String, sub: &Option<String>, out: &mut Vec<(Option<String>, Table)>| {
        for t in tables(buf) {
            out.push((sub.clone(), t));
        }
        buf.clear();
    };
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            if in_section {
                flush(&mut buf, &sub, &mut out);
            }
            in_section = h.trim() == heading;
            sub = None;
            continue;
        }
        if !in_section {
            continue;
        }
        if let Some(h) = line.strip_prefix("### ") {
            flush(&mut buf, &sub, &mut out);
            sub = Some(h.trim().to_string());
            continue;
        }
        buf.push_str(line);
        buf.push('\n');
    }
    if in_section {
        flush(&mut buf, &sub, &mut out);
    }
    out
}

/// Strip markdown code quoting: `` `x` `` → `x`.
pub fn unquote(cell: &str) -> String {
    let s = cell.trim();
    if s.starts_with("``") && s.ends_with("``") && s.len() >= 4 {
        return s[2..s.len() - 2].trim().to_string();
    }
    s.trim_matches('`').trim().to_string()
}

/// Every backticked token in a cell.
pub fn code_spans(cell: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = cell;
    while let Some(a) = rest.find('`') {
        let after = &rest[a + 1..];
        match after.find('`') {
            Some(b) => {
                out.push(after[..b].to_string());
                rest = &after[b + 1..];
            }
            None => break,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_marked_contexts_block() {
        let t = marked_table(SPEC_09, "contexts");
        assert_eq!(t.header[0], "Context");
        assert!(t.rows.len() >= 18);
    }

    #[test]
    fn splits_cells_with_code_pipes() {
        assert_eq!(split_row("| a | `x|y` | c |"), vec!["a", "`x|y`", "c"]);
    }
}
