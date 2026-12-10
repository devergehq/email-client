//! Search (SRC, 07): the query language, provider search fanned out across
//! accounts, the watermark merge, saved searches, recents, autocomplete,
//! highlighting and find in thread. Logic without GPUI lives here; drawing
//! lives in `crate::views::search`. Owned by the search area worker.
//!
//! The async engine (`engine`) runs on the app's tokio runtime; its results
//! reach a window through [`deliver`], which keeps the selection and the
//! selected row's screen position (REQ-SRC-28). Queries the window wants
//! run are queued in [`SearchArea::runs`] for the app to start.

pub mod engine;
pub mod find;
pub mod local;
pub mod merge;
pub mod operators;
pub mod plan;
pub mod query;
pub mod saved;
pub mod source;

use crate::areas::{with_area, Area, Slot};
use crate::state::mailbox::{Row, View};
use crate::views::main::model::{Pane, WindowModel};
use crate::views::main::MainView;
use find::{Find, FindMessage};
use gpui::{AnyElement, Context};
use merge::{Merge, ResultList};
use operators::{Suggestion, Vocabulary};
use query::ParseError;
use riffle_core::ids::ThreadId;
use saved::SavedSearches;
use std::collections::{BTreeMap, BTreeSet};

/// Recent searches kept (REQ-SRC-10).
pub const RECENT_MAX: usize = 20;

/// Where `/` was pressed, restored by `Esc` (REQ-SRC-01).
#[derive(Clone, Debug)]
pub struct Prior {
    pub view: View,
    pub cursor: usize,
    pub scroll_top: usize,
    pub selection: BTreeSet<ThreadId>,
    pub focus: Pane,
}

/// A chip above the results (07 "Scope chips").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chip {
    pub account: String,
    pub text: String,
    pub error: bool,
    pub pending: bool,
    /// The retry command's argument, for an error chip.
    pub retry: Option<String>,
}

#[derive(Default)]
pub struct SearchArea {
    pub prior: Option<Prior>,
    /// Newest first.
    pub recent: Vec<String>,
    pub recent_cursor: Option<usize>,
    /// The parse error of the text last run, underlined in the box.
    pub error: Option<ParseError>,
    /// Results per query (the text of `View::Search`).
    pub results: BTreeMap<String, ResultList>,
    pub merges: BTreeMap<String, Merge>,
    /// Account id → short name, for chips.
    pub account_names: BTreeMap<String, String>,
    /// Queries waiting for the app's engine to run them.
    pub runs: Vec<String>,
    /// Accounts whose failed search the user asked to retry: (query, account).
    pub retries: Vec<(String, String)>,
    pub saved: SavedSearches,
    pub vocab: Vocabulary,
    pub find: Find,
    pub find_open: bool,
    /// The open thread's text as the reader shows it (set by the reader).
    pub thread_text: Vec<FindMessage>,
}

impl SearchArea {
    /// The query behind a search view: a saved search's name maps to its query.
    pub fn query_of(&self, v: &View) -> Option<String> {
        match v {
            View::Search(q) => Some(self.saved.get(q).map(|s| s.query.clone()).unwrap_or_else(|| q.clone())),
            _ => None,
        }
    }

    /// Words to highlight in snippets and the reader for the current view.
    pub fn highlight_terms(&self, v: &View) -> Vec<String> {
        self.query_of(v).and_then(|q| query::parse(&q).ok().flatten()).map(|n| local::highlight_terms(&n)).unwrap_or_default()
    }

    pub fn suggestions(&self, text: &str) -> Vec<Suggestion> {
        operators::suggest(text, &self.vocab)
    }

    pub fn chips(&self, q: &str) -> Vec<Chip> {
        let Some(m) = self.merges.get(q) else { return vec![] };
        m.accounts
            .iter()
            .map(|(a, s)| {
                let name = self.account_names.get(a.as_str()).cloned().unwrap_or_else(|| a.to_string());
                let (text, error, pending) = match (&s.error, s.pending, s.answered) {
                    (Some(e), _, _) => (format!("{name}: {}", e.chip()), true, false),
                    (None, true, _) => (format!("{name}: loading…"), false, true),
                    (None, false, true) => (format!("{name}: server"), false, false),
                    (None, false, false) => (format!("{name}: waiting"), false, true),
                };
                Chip { account: name, text, error, pending, retry: s.error.as_ref().map(|_| a.to_string()) }
            })
            .collect()
    }

    fn remember(&mut self, q: &str) {
        self.recent.retain(|r| r != q);
        self.recent.insert(0, q.to_string());
        self.recent.truncate(RECENT_MAX);
    }

    /// Save `query` under `name`: settings, sidebar and palette (REQ-SRC-20).
    pub fn save_search(&mut self, w: &mut WindowModel, name: &str, query: &str) -> Result<(), ParseError> {
        self.saved.save(name, query)?;
        let mut s = w.shared.borrow_mut();
        if !s.mailbox.saved_searches.iter().any(|n| n == name) {
            s.mailbox.saved_searches.push(name.to_string());
        }
        Ok(())
    }

    fn open(&mut self, w: &mut WindowModel) {
        if w.focus != Pane::Search {
            self.prior = Some(Prior { view: w.view.clone(), cursor: w.cursor, scroll_top: w.scroll_top, selection: w.selection.clone(), focus: w.focus });
        }
        w.focus = Pane::Search;
        self.vocab = vocabulary(&w.shared.borrow().mailbox);
        self.recent_cursor = if w.search.text.is_empty() && !self.recent.is_empty() { Some(0) } else { None };
    }

    fn close(&mut self, w: &mut WindowModel) {
        self.error = None;
        self.recent_cursor = None;
        match self.prior.take() {
            Some(p) => {
                if w.view != p.view {
                    w.go(p.view);
                }
                w.cursor = p.cursor;
                w.scroll_top = p.scroll_top;
                w.selection = p.selection;
                w.focus = if p.focus == Pane::Search { Pane::List } else { p.focus };
            }
            None => w.focus = Pane::List,
        }
    }

    fn run_query(&mut self, w: &mut WindowModel) {
        let typed = w.search.text.trim().to_string();
        let text = if typed.is_empty() { self.recent_cursor.and_then(|i| self.recent.get(i).cloned()).unwrap_or_default() } else { typed };
        if text.is_empty() {
            return;
        }
        match query::parse(&text) {
            Err(e) => {
                // Never sent (REQ-SRC-07); the box keeps focus with the error underlined.
                self.error = Some(e);
                w.focus = Pane::Search;
            }
            Ok(_) => {
                self.error = None;
                self.recent_cursor = None;
                self.remember(&text);
                self.runs.push(text.clone());
                w.go(View::Search(text));
                w.focus = Pane::List;
            }
        }
    }
}

/// Deliver a merge for query `q` to the window: the result list follows it
/// without moving the selection (REQ-SRC-28).
pub fn deliver(w: &mut WindowModel, q: &str, m: &Merge) {
    with_area::<SearchArea, _>(w, |a, w| {
        let showing = a.query_of(&w.view).as_deref() == Some(q);
        let list = a.results.entry(q.to_string()).or_default();
        if showing {
            list.cursor = w.cursor;
            list.scroll_top = w.scroll_top;
        }
        list.replace(m.shown());
        if showing {
            w.cursor = list.cursor;
            w.scroll_top = list.scroll_top;
        }
        a.merges.insert(q.to_string(), m.clone());
    });
}

/// Autocomplete's data from every account: senders and recipients, labels
/// and account names (REQ-SRC-09).
pub fn vocabulary(mb: &crate::state::mailbox::Mailbox) -> Vocabulary {
    let mut addresses = BTreeSet::new();
    for m in mb.messages.values() {
        for a in std::iter::once(&m.from).chain(&m.to).chain(&m.cc) {
            addresses.insert(a.email.to_lowercase());
        }
    }
    let mut labels = BTreeSet::new();
    let mut accounts = vec![];
    for a in &mb.accounts {
        labels.extend(a.labels.iter().cloned());
        accounts.push(a.short_label.clone());
        accounts.push(a.account.email.clone());
    }
    Vocabulary { addresses: addresses.into_iter().collect(), labels: labels.into_iter().collect(), accounts }
}

/// The saved searches pinned as inbox split tabs (REQ-SRC-21).
pub fn splits(w: &mut WindowModel) -> Vec<String> {
    area(w, |a, _| a.saved.splits().iter().map(|s| s.name.clone()).collect()).unwrap_or_default()
}

/// Run a closure on the window's search area.
pub fn area<R>(w: &mut WindowModel, f: impl FnOnce(&mut SearchArea, &mut WindowModel) -> R) -> Option<R> {
    with_area::<SearchArea, _>(w, f)
}

impl Area for SearchArea {
    fn name(&self) -> &'static str {
        "search"
    }

    fn run(&mut self, w: &mut WindowModel, cmd: &str, arg: Option<&str>) -> bool {
        match cmd {
            "riffle.search" => self.open(w),
            "riffle.search.close" => self.close(w),
            "riffle.search.run" => self.run_query(w),
            "riffle.search.recent_next" | "riffle.search.recent_previous" => {
                if self.recent.is_empty() {
                    return true;
                }
                let n = self.recent.len();
                let fwd = cmd.ends_with("next");
                self.recent_cursor = Some(match self.recent_cursor {
                    None => 0,
                    Some(i) if fwd => (i + 1).min(n - 1),
                    Some(i) => i.saturating_sub(1),
                });
            }
            "riffle.search.save" => {
                let Some(q) = self.query_of(&w.view).or_else(|| Some(w.search.text.trim().to_string()).filter(|s| !s.is_empty())) else { return true };
                let name = arg.map(str::to_string).unwrap_or_else(|| q.clone());
                if let Err(e) = self.save_search(w, &name, &q) {
                    self.error = Some(e);
                }
            }
            "riffle.search.retry" => {
                if let (Some(q), Some(a)) = (self.query_of(&w.view), arg) {
                    self.retries.push((q, a.to_string()));
                }
            }
            "riffle.find" => {
                self.find_open = true;
                if let Some(q) = arg {
                    self.find.run(q, &mut self.thread_text);
                }
            }
            "riffle.find_next" | "riffle.find_previous" => {
                self.find.next(&mut self.thread_text, cmd == "riffle.find_next");
            }
            _ => return false,
        }
        true
    }

    fn rows(&self, view: &View, _w: &WindowModel) -> Option<Vec<Row>> {
        let q = self.query_of(view)?;
        let list = self.results.get(&q)?;
        Some(list.rows.iter().map(|h| Row { thread: h.thread.clone(), account: h.account.clone(), critical_band: false }).collect())
    }

    fn render(&self, slot: Slot, w: &WindowModel, cx: &mut Context<MainView>) -> Option<AnyElement> {
        match slot {
            Slot::Overlay => crate::views::search::overlay(self, w, cx),
            _ => None,
        }
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }
}
