//! A minimal editable text buffer with its own typing undo (D77): used by the
//! search box, the palette query and the compose host's fields.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextBuffer {
    pub text: String,
    /// Cursor as a char offset.
    pub cursor: usize,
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

    pub fn insert(&mut self, s: &str) {
        self.snapshot();
        let b = self.byte(self.cursor);
        self.text.insert_str(b, s);
        self.cursor += s.chars().count();
    }

    pub fn backspace(&mut self) {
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
        self.cursor = c.min(self.text.chars().count());
    }

    pub fn clear(&mut self) {
        self.snapshot();
        self.text.clear();
        self.cursor = 0;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some((t, c)) = self.undo.pop() else { return false };
        self.redo.push((std::mem::replace(&mut self.text, t), self.cursor));
        self.cursor = c;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some((t, c)) = self.redo.pop() else { return false };
        self.undo.push((std::mem::replace(&mut self.text, t), self.cursor));
        self.cursor = c;
        true
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }
}
