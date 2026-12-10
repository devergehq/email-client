//! Find in thread (`riffle.find`, REQ-SRC-13): searches the open thread's
//! text, including collapsed messages and quoted text, and expands whatever
//! holds the current match.

/// One message of the open thread as the reader shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FindMessage {
    pub body: String,
    /// Quoted history, hidden behind an expand control until expanded.
    pub quote: String,
    pub collapsed: bool,
    pub quote_expanded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub message: usize,
    pub in_quote: bool,
    pub range: std::ops::Range<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Find {
    pub query: String,
    pub matches: Vec<Match>,
    pub current: Option<usize>,
}

impl Find {
    /// Search `thread` for `query` (case-insensitive) and expand the
    /// message and quote holding the first match.
    pub fn run(&mut self, query: &str, thread: &mut [FindMessage]) {
        self.query = query.to_string();
        self.matches.clear();
        let q = query.to_lowercase();
        if !q.is_empty() {
            for (i, m) in thread.iter().enumerate() {
                for (in_quote, text) in [(false, &m.body), (true, &m.quote)] {
                    let lower = text.to_lowercase();
                    let mut from = 0;
                    while let Some(at) = lower[from..].find(&q) {
                        self.matches.push(Match { message: i, in_quote, range: from + at..from + at + q.len() });
                        from += at + q.len();
                    }
                }
            }
        }
        self.current = if self.matches.is_empty() { None } else { Some(0) };
        self.reveal(thread);
    }

    pub fn next(&mut self, thread: &mut [FindMessage], forward: bool) {
        let n = self.matches.len();
        if n == 0 {
            return;
        }
        self.current = Some(match self.current {
            None => 0,
            Some(c) if forward => (c + 1) % n,
            Some(c) => (c + n - 1) % n,
        });
        self.reveal(thread);
    }

    fn reveal(&self, thread: &mut [FindMessage]) {
        if let Some(m) = self.current.and_then(|c| self.matches.get(c)) {
            let t = &mut thread[m.message];
            t.collapsed = false;
            if m.in_quote {
                t.quote_expanded = true;
            }
        }
    }
}
