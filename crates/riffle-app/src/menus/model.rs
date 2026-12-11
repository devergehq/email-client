//! The menu bar as 11 defines it, parsed from 11's tables (11 owns the tree;
//! 09 owns the keys, D29). Each "Enabled when" cell is compiled to a
//! [`Cond`]; a cell this parser does not understand is a test failure, so a
//! spec edit cannot silently enable an item.

use crate::spec::{self, code_spans};
use std::sync::OnceLock;

/// The ten top-level menus in 11's order (D90).
pub const TOP_LEVEL: [&str; 10] = ["Riffle", "File", "Edit", "View", "Go", "Mailbox", "Message", "Format", "Window", "Help"];

const SECTIONS: [(&str, &str); 10] = [
    ("App menu (Riffle)", "Riffle"),
    ("File", "File"),
    ("Edit", "Edit"),
    ("View", "View"),
    ("Go", "Go"),
    ("Mailbox", "Mailbox"),
    ("Message", "Message"),
    ("Format", "Format"),
    ("Window", "Window"),
    ("Help", "Help"),
];

/// One atom of an "Enabled when" rule.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Atom {
    Always,
    Selection,
    Single,
    Compose,
    ComposeText,
    ComposeInline,
    Reader,
    ReaderFocus,
    Online,
    ListFocus,
    InInboxOrOther,
    MainWindow,
    WindowKey,
    MainOrThreadWindowKey,
    WindowOpen,
    TwoWindows,
    McpEnabled,
    GmailAccount,
    ThreadTwoPlus,
    HasAttachments,
    DarkMode,
    HtmlMessage,
    BlockedRemote,
    ListUnsubscribe,
    TwoRecipients,
    ActiveFind,
    ZoomNot100,
    AtLeastOneAccount,
    TwoAccounts,
    AccountExists,
    SelectedAccount,
    SelectedAccountOnline,
    BannerAccount,
    AccountOnlineAuthorised,
    TrashNotEmpty,
    SpamNotEmpty,
    ViewUnread,
    InboxViewWithThreads,
    SearchActive,
    SavedSearches,
    ScreenerOn,
    PossiblyCritical,
    NotDefaultMailto,
    NotAtTop,
    ListHasMore,
    HistoryBack,
    HistoryForward,
    NotLastMessage,
    NotFirstMessage,
    SelectionNotInInbox,
    SelectionInInboxView,
    ScreenerSender,
    AgentDraftSelected,
    DraftIsReply,
    RecipientAndAccount,
    UndoAvailable,
    TextUndoAvailable,
    RedoAvailable,
    TextSelection,
    EditableFocus,
    QuotedLinesSelected,
}

/// A rule: OR of ANDs of atoms, or hidden until a feature ships.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Cond {
    Hidden,
    Any(Vec<Vec<Atom>>),
}

fn strip_comments(cell: &str) -> String {
    let mut s = cell.replace("**", "");
    // Remove parentheticals.
    while let (Some(a), Some(b)) = (s.find('('), s.find(')')) {
        if b <= a {
            break;
        }
        s.replace_range(a..=b, "");
    }
    // Drop explanatory tails.
    for sep in ["; ", ". "] {
        if let Some(i) = s.find(sep) {
            s.truncate(i);
        }
    }
    s.trim().trim_end_matches('.').trim().to_lowercase()
}

fn atom(t: &str) -> Option<Atom> {
    let t = t.trim().trim_start_matches("and ").trim();
    Some(match t {
        "always" | "always enabled" | "system" => Atom::Always,
        "*selection*" => Atom::Selection,
        "*single*" => Atom::Single,
        "*compose*" => Atom::Compose,
        "*compose* text" | "*compose* body" => Atom::ComposeText,
        "inline composer" => Atom::ComposeInline,
        "*reader*" => Atom::Reader,
        "*reader* focus" => Atom::ReaderFocus,
        "*online*" => Atom::Online,
        "list focus" => Atom::ListFocus,
        "in inbox-or-other" | "in inbox or other" => Atom::InInboxOrOther,
        "selected lines start with `>`" => Atom::QuotedLinesSelected,
        "main window" => Atom::MainWindow,
        "a window is key" => Atom::WindowKey,
        "a main-or-thread window is key" => Atom::MainOrThreadWindowKey,
        "a window is open" => Atom::WindowOpen,
        "2+ windows open" => Atom::TwoWindows,
        "mcp server enabled" => Atom::McpEnabled,
        "gmail account" => Atom::GmailAccount,
        "thread of 2+ messages" => Atom::ThreadTwoPlus,
        "the message has attachments" => Atom::HasAttachments,
        "dark mode" => Atom::DarkMode,
        "html message" => Atom::HtmlMessage,
        "the message has blocked remote content" => Atom::BlockedRemote,
        "the message has a `list-unsubscribe` header" => Atom::ListUnsubscribe,
        "the message has 2+ recipients" => Atom::TwoRecipients,
        "an active find" => Atom::ActiveFind,
        "zoom is not 100 %" => Atom::ZoomNot100,
        "at least one account" => Atom::AtLeastOneAccount,
        "2+ accounts" => Atom::TwoAccounts,
        "the account exists" => Atom::AccountExists,
        "the selected account" => Atom::SelectedAccount,
        "the account whose banner is showing" => Atom::BannerAccount,
        "that account is online and authorised" => Atom::AccountOnlineAuthorised,
        "that account's trash is not empty" => Atom::TrashNotEmpty,
        "that account's spam is not empty" => Atom::SpamNotEmpty,
        "the view has unread threads" => Atom::ViewUnread,
        "an inbox view with threads" => Atom::InboxViewWithThreads,
        "a search is active" => Atom::SearchActive,
        "1+ saved searches" => Atom::SavedSearches,
        "the screener is on for at least one account" => Atom::ScreenerOn,
        "at least one possibly-critical item" => Atom::PossiblyCritical,
        "riffle is not the default `mailto:` handler" => Atom::NotDefaultMailto,
        "not at the top" => Atom::NotAtTop,
        "list has more threads" => Atom::ListHasMore,
        "navigation history exists" => Atom::HistoryBack,
        "forward history exists" => Atom::HistoryForward,
        "not the last message" => Atom::NotLastMessage,
        "not the first message" => Atom::NotFirstMessage,
        "*selection* not in the inbox" => Atom::SelectionNotInInbox,
        "*selection* in an inbox view" => Atom::SelectionInInboxView,
        "*selection* from a sender waiting in the screener" => Atom::ScreenerSender,
        "an agent draft is selected" | "an agent draft is selected in agent drafts" => Atom::AgentDraftSelected,
        "as send" => Atom::RecipientAndAccount,
        "the draft is a reply" => Atom::DraftIsReply,
        "a recipient and an account selected" => Atom::RecipientAndAccount,
        "the one undo stack is not empty" | "an undone action exists" => {
            if t.starts_with("an undone") {
                Atom::RedoAvailable
            } else {
                Atom::UndoAvailable
            }
        }
        "text undo is available in a text field" => Atom::TextUndoAvailable,
        "text selection" | "text selection in an editable field" => Atom::TextSelection,
        "an editable field has focus" => Atom::EditableFocus,
        _ => return None,
    })
}

/// Compile an "Enabled when" cell.
pub fn parse_enabled(cell: &str) -> Result<Cond, String> {
    let raw = cell.to_lowercase();
    if raw.contains("hidden until") {
        return Ok(Cond::Hidden);
    }
    let s = strip_comments(cell).replace("a main or thread window", "a main-or-thread window").replace("in inbox or other", "in inbox-or-other");
    if s.is_empty() {
        return Ok(Cond::Any(vec![vec![Atom::Always]]));
    }
    let mut ors = Vec::new();
    for alt in s.split(", or ").flat_map(|a| a.split(" or ").map(str::to_string).collect::<Vec<_>>()) {
        let mut ands = Vec::new();
        // "*selected account, *online*" style lists are conjunctions.
        for part in alt.split(", ") {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            match atom(part) {
                Some(a) => ands.push(a),
                None => return Err(format!("unknown condition {part:?} in {cell:?}")),
            }
        }
        ors.push(ands);
    }
    Ok(Cond::Any(ors))
}

/// The state an "Enabled when" rule reads. The window fills it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuState {
    pub selection: usize,
    pub compose: bool,
    pub compose_text: bool,
    pub compose_inline: bool,
    pub reader: bool,
    pub reader_focus: bool,
    pub online: bool,
    pub list_focus: bool,
    pub in_inbox_or_other: bool,
    pub main_window: bool,
    pub window_key: bool,
    pub thread_window_key: bool,
    pub windows_open: usize,
    pub mcp_enabled: bool,
    pub gmail_account: bool,
    pub thread_messages: usize,
    pub attachments: usize,
    pub dark_mode: bool,
    pub html_message: bool,
    pub blocked_remote: bool,
    pub list_unsubscribe: bool,
    pub recipients: usize,
    pub active_find: bool,
    pub zoom_not_100: bool,
    pub accounts: usize,
    pub selected_account: bool,
    pub selected_account_online: bool,
    pub banner_account: bool,
    pub trash_not_empty: bool,
    pub spam_not_empty: bool,
    pub view_unread: bool,
    pub inbox_view: bool,
    pub view_threads: usize,
    pub search_active: bool,
    pub saved_searches: usize,
    pub screener_on: bool,
    pub possibly_critical: bool,
    pub default_mailto: bool,
    pub at_top: bool,
    pub list_has_more: bool,
    pub history_back: bool,
    pub history_forward: bool,
    pub last_message: bool,
    pub first_message: bool,
    pub selection_in_inbox: bool,
    pub screener_sender: bool,
    pub agent_draft_selected: bool,
    pub draft_is_reply: bool,
    pub draft_has_recipient: bool,
    pub undo: bool,
    pub text_undo: bool,
    pub redo: bool,
    pub text_selection: bool,
    pub editable_focus: bool,
    pub quoted_lines_selected: bool,
}

impl MenuState {
    pub fn atom(&self, a: &Atom) -> bool {
        use Atom::*;
        match a {
            Always => true,
            Selection => self.selection >= 1,
            Single => self.selection == 1,
            Compose => self.compose,
            ComposeText => self.compose && self.compose_text,
            ComposeInline => self.compose && self.compose_inline,
            Reader => self.reader,
            ReaderFocus => self.reader && self.reader_focus,
            Online => self.online,
            ListFocus => self.list_focus,
            InInboxOrOther => self.in_inbox_or_other,
            MainWindow => self.main_window,
            WindowKey => self.window_key,
            MainOrThreadWindowKey => self.main_window || self.thread_window_key,
            WindowOpen => self.windows_open >= 1,
            TwoWindows => self.windows_open >= 2,
            McpEnabled => self.mcp_enabled,
            GmailAccount => self.gmail_account,
            ThreadTwoPlus => self.thread_messages >= 2,
            HasAttachments => self.attachments >= 1,
            DarkMode => self.dark_mode,
            HtmlMessage => self.html_message,
            BlockedRemote => self.blocked_remote,
            ListUnsubscribe => self.list_unsubscribe,
            TwoRecipients => self.recipients >= 2,
            ActiveFind => self.active_find,
            ZoomNot100 => self.zoom_not_100,
            AtLeastOneAccount => self.accounts >= 1,
            TwoAccounts => self.accounts >= 2,
            AccountExists => self.accounts >= 1,
            SelectedAccount => self.selected_account,
            SelectedAccountOnline => self.selected_account && self.selected_account_online,
            BannerAccount => self.banner_account,
            AccountOnlineAuthorised => self.selected_account_online,
            TrashNotEmpty => self.trash_not_empty,
            SpamNotEmpty => self.spam_not_empty,
            ViewUnread => self.view_unread,
            InboxViewWithThreads => self.inbox_view && self.view_threads > 0,
            SearchActive => self.search_active,
            SavedSearches => self.saved_searches >= 1,
            ScreenerOn => self.screener_on,
            PossiblyCritical => self.possibly_critical,
            NotDefaultMailto => !self.default_mailto,
            NotAtTop => !self.at_top,
            ListHasMore => self.list_has_more,
            HistoryBack => self.history_back,
            HistoryForward => self.history_forward,
            NotLastMessage => self.reader && !self.last_message,
            NotFirstMessage => self.reader && !self.first_message,
            SelectionNotInInbox => self.selection >= 1 && !self.selection_in_inbox,
            SelectionInInboxView => self.selection >= 1 && self.inbox_view,
            ScreenerSender => self.selection >= 1 && self.screener_sender,
            AgentDraftSelected => self.agent_draft_selected,
            DraftIsReply => self.draft_is_reply,
            RecipientAndAccount => self.compose && self.draft_has_recipient && self.accounts >= 1,
            UndoAvailable => self.undo,
            TextUndoAvailable => self.text_undo,
            RedoAvailable => self.redo,
            TextSelection => self.text_selection,
            EditableFocus => self.editable_focus,
            QuotedLinesSelected => self.quoted_lines_selected,
        }
    }

    pub fn eval(&self, c: &Cond) -> Option<bool> {
        match c {
            Cond::Hidden => None,
            Cond::Any(ors) => Some(ors.iter().any(|ands| ands.iter().all(|a| self.atom(a)))),
        }
    }
}

/// One row of a menu-bar table in 11.
#[derive(Clone, Debug)]
pub struct SpecItem {
    pub menu: &'static str,
    /// The Item cell as written ("Find ▸ Search Mail…", "Star / Unstar").
    pub item: String,
    /// The primary command (first non-`system` id), if any.
    pub command: Option<String>,
    /// Every command id the row names.
    pub commands: Vec<String>,
    pub system: bool,
    pub shortcut_cell: String,
    pub key_cell: String,
    pub enabled_cell: String,
    pub cond: Result<Cond, String>,
}

impl SpecItem {
    pub fn is_separator(&self) -> bool {
        self.item == "—"
    }
}

/// 11's menu-bar rows, in order.
pub fn spec_items() -> &'static [SpecItem] {
    static I: OnceLock<Vec<SpecItem>> = OnceLock::new();
    I.get_or_init(|| {
        let mut out = Vec::new();
        for (heading, menu) in SECTIONS {
            for (_, t) in spec::tables_under(spec::SPEC_11, heading) {
                let (Some(ic), Some(cc), Some(sc), Some(kc), Some(ec)) =
                    (t.col("Item"), t.col("Command"), t.col("⌘ shortcut"), t.col("Key"), t.col("Enabled when"))
                else {
                    continue;
                };
                for r in &t.rows {
                    let spans = code_spans(&r[cc]);
                    let commands: Vec<String> = spans.iter().filter(|s| s.as_str() != "system").cloned().collect();
                    let system = spans.iter().any(|s| s == "system");
                    out.push(SpecItem {
                        menu,
                        item: r[ic].trim().to_string(),
                        command: commands.first().cloned(),
                        commands,
                        system,
                        shortcut_cell: r[sc].trim().to_string(),
                        key_cell: r[kc].trim().to_string(),
                        enabled_cell: r[ec].trim().to_string(),
                        cond: if r[ic].trim() == "—" { Ok(Cond::Any(vec![vec![Atom::Always]])) } else { parse_enabled(&r[ec]) },
                    });
                }
            }
        }
        out
    })
}

/// The Dock menu rows (11 "Dock menu").
pub fn dock_items() -> Vec<(String, Option<String>)> {
    spec::tables_under(spec::SPEC_11, "Dock menu")
        .into_iter()
        .flat_map(|(_, t)| t.rows.clone())
        .map(|r| (r[0].trim().to_string(), code_spans(&r[1]).into_iter().next()))
        .collect()
}

/// A context-menu table (11 "Context menus") by sub-heading.
pub fn context_table(sub: &str) -> Vec<Vec<String>> {
    spec::tables_under(spec::SPEC_11, "Context menus")
        .into_iter()
        .filter(|(h, _)| h.as_deref() == Some(sub))
        .flat_map(|(_, t)| t.rows)
        .collect()
}
