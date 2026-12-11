//! Which cards of a thread open expanded, and where focus lands (REQ-RDR-01).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardState {
    Expanded,
    /// One line: sender, snippet, date.
    Collapsed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadLayout {
    /// Oldest first, as drawn top to bottom.
    pub cards: Vec<CardState>,
    /// Index of the focused card.
    pub focus: usize,
}

/// `unread[i]` is the unread state of the i-th message, oldest first.
pub fn layout(unread: &[bool]) -> ThreadLayout {
    let n = unread.len();
    if n == 0 {
        return ThreadLayout { cards: vec![], focus: 0 };
    }
    let newest = n - 1;
    let cards = unread
        .iter()
        .enumerate()
        .map(|(i, &u)| if u || i == newest { CardState::Expanded } else { CardState::Collapsed })
        .collect();
    let focus = unread.iter().position(|&u| u).unwrap_or(newest);
    ThreadLayout { cards, focus }
}
