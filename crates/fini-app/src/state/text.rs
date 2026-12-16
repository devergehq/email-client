//! A minimal editable text buffer with its own typing undo (D77): used by the
//! search box, the palette query and the compose host's fields.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextBuffer {
    pub text: String,
    /// Cursor as a char offset.
    pub cursor: usize,
    /// The other end of the selection, when one is made (shift+arrows);
    /// the selection runs between it and the cursor (REQ-CMP-19).
    pub anchor: Option<usize>,
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
}

impl TextBuffer {
    pub fn new(text: &str) -> Self {
        TextBuffer { text: text.to_string(), cursor: text.chars().count(), ..Default::default() }
    }

    fn snapshot(&mut self) {
        self.undo.push((self.text.clone(), self.cursor));
        self.redo.clear();
    }

    fn byte(&self, ch: usize) -> usize {
        self.text.char_indices().nth(ch).map(|(b, _)| b).unwrap_or(self.text.len())
    }

    /// The selected char range, if any is non-empty.
    pub fn selection(&self) -> Option<std::ops::Range<usize>> {
        let a = self.anchor?;
        (a != self.cursor).then(|| a.min(self.cursor)..a.max(self.cursor))
    }

    /// Select a char range; the cursor goes to its end.
    pub fn select(&mut self, r: std::ops::Range<usize>) {
        let n = self.text.chars().count();
        self.anchor = Some(r.start.min(n));
        self.cursor = r.end.min(n);
    }

    /// ← / → move the cursor one char; with shift they extend the selection.
    /// Without shift, a selection collapses to its start or end.
    pub fn move_cursor(&mut self, d: isize, extend: bool) {
        if extend {
            self.anchor.get_or_insert(self.cursor);
        } else if let Some(r) = self.selection() {
            self.cursor = if d < 0 { r.start } else { r.end };
            self.anchor = None;
            return;
        } else {
            self.anchor = None;
        }
        let n = self.text.chars().count() as isize;
        self.cursor = (self.cursor as isize + d).clamp(0, n) as usize;
    }

    /// Remove the selected text (no undo snapshot); returns whether there was one.
    fn cut_selection(&mut self) -> bool {
        let Some(r) = self.selection() else {
            self.anchor = None;
            return false;
        };
        let (a, b) = (self.byte(r.start), self.byte(r.end));
        self.text.replace_range(a..b, "");
        self.cursor = r.start;
        self.anchor = None;
        true
    }

    pub fn insert(&mut self, s: &str) {
        self.snapshot();
        self.cut_selection();
        let b = self.byte(self.cursor);
        self.text.insert_str(b, s);
        self.cursor += s.chars().count();
    }

    pub fn backspace(&mut self) {
        if self.selection().is_some() {
            self.snapshot();
            self.cut_selection();
            return;
        }
        self.anchor = None;
        if self.cursor == 0 {
            return;
        }
        self.snapshot();
        let a = self.byte(self.cursor - 1);
        let b = self.byte(self.cursor);
        self.text.replace_range(a..b, "");
        self.cursor -= 1;
    }

    pub fn set_cursor(&mut self, c: usize) {
        self.anchor = None;
        self.cursor = c.min(self.text.chars().count());
    }

    pub fn clear(&mut self) {
        self.snapshot();
        self.text.clear();
        self.cursor = 0;
        self.anchor = None;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some((t, c)) = self.undo.pop() else { return false };
        self.redo.push((std::mem::replace(&mut self.text, t), self.cursor));
        self.cursor = c;
        self.anchor = None;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some((t, c)) = self.redo.pop() else { return false };
        self.undo.push((std::mem::replace(&mut self.text, t), self.cursor));
        self.cursor = c;
        self.anchor = None;
        true
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// The entity at the start of `s` (which starts with `&`): its character and length.
pub fn entity(s: &str) -> Option<(char, usize)> {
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
        "hellip" => '…',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "ndash" => '–',
        n if n.starts_with("#x") => char::from_u32(u32::from_str_radix(&n[2..], 16).ok()?)?,
        n if n.starts_with('#') => char::from_u32(n[1..].parse().ok()?)?,
        _ => return None,
    };
    Some((c, end + 1))
}

/// Decode the common HTML entities. Gmail sends a message's snippet
/// HTML-escaped (`Haven&#39;t`); Fini shows it as text (D162). Unknown
/// entities and a bare `&` are left as they are.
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
