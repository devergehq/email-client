//! The command registry (09 "Model"): every user action is a named command
//! with a title, aliases, a category and an enabled-when predicate. Menus,
//! the palette, toolbar buttons, footer hints and the keymap all use these
//! ids. Ids come from 09 (binding table plus registry); titles come from
//! 11's menu items where a command has one, else 09's action text.

use crate::keymap::{known_commands, table_rows};
use crate::spec::{self, marked_table, unquote};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The shortcut-overlay groups (REQ-KEY-14), in display order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Category {
    Navigation,
    Triage,
    Classify,
    Compose,
    View,
    Search,
    GoTo,
    Accounts,
    Attachments,
    Agents,
}

impl Category {
    pub const ALL: [Category; 10] = [
        Category::Navigation,
        Category::Triage,
        Category::Classify,
        Category::Compose,
        Category::View,
        Category::Search,
        Category::GoTo,
        Category::Accounts,
        Category::Attachments,
        Category::Agents,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Category::Navigation => "Navigation",
            Category::Triage => "Triage",
            Category::Classify => "Classify",
            Category::Compose => "Compose",
            Category::View => "View",
            Category::Search => "Search",
            Category::GoTo => "Go to",
            Category::Accounts => "Accounts",
            Category::Attachments => "Attachments",
            Category::Agents => "Agents",
        }
    }

    pub fn of(id: &str) -> Category {
        let has = |p: &str| id.starts_with(p);
        if has("riffle.go_to.") {
            Category::GoTo
        } else if has("riffle.classify.") {
            Category::Classify
        } else if has("riffle.attachment.") {
            Category::Attachments
        } else if has("agents.") || has("riffle.agent_draft.") || id == "riffle.window.agent_activity" {
            Category::Agents
        } else if has("riffle.account.") || has("riffle.sync") || id == "riffle.reauth_account" || id == "riffle.toggle_offline" {
            Category::Accounts
        } else if has("riffle.search") || has("riffle.find") || id == "text.find" {
            Category::Search
        } else if has("riffle.compose")
            || has("riffle.send")
            || has("riffle.reply")
            || has("riffle.forward")
            || has("riffle.quote.")
            || has("text.")
            || has("spelling.")
            || has("autocomplete.")
            || id == "riffle.redirect"
        {
            Category::Compose
        } else if [
            "riffle.next",
            "riffle.previous",
            "riffle.first",
            "riffle.last",
            "riffle.open",
            "riffle.open_in_window",
            "riffle.back",
            "riffle.next_split",
            "riffle.previous_split",
            "riffle.select",
            "riffle.select_next",
            "riffle.select_previous",
            "riffle.select_all",
            "riffle.focus_next_pane",
            "riffle.focus_previous_pane",
            "riffle.history.back",
            "riffle.history.forward",
            "riffle.next_message",
            "riffle.previous_message",
            "riffle.page_down",
            "riffle.page_up",
            "riffle.expand_all",
            "riffle.collapse_all",
            "palette.next",
            "palette.previous",
            "palette.run",
            "palette.go_to",
        ]
        .contains(&id)
        {
            Category::Navigation
        } else if [
            "riffle.done",
            "riffle.undone",
            "riffle.star",
            "riffle.undo",
            "riffle.redo",
            "riffle.toggle_read",
            "riffle.snooze",
            "riffle.mute",
            "riffle.label",
            "riffle.move",
            "riffle.trash",
            "riffle.spam",
            "riffle.screener.allow",
            "riffle.screener.block",
            "riffle.screener.allow_notifications",
            "riffle.screener.allow_marketing",
            "riffle.copy_thread",
            "riffle.copy_message_id",
            "riffle.copy_gmail_link",
            "riffle.copy_sender",
            "riffle.done_all_in_view",
            "riffle.mark_all_read",
            "riffle.unsubscribe",
            "riffle.save_as",
            "riffle.print",
            "riffle.empty_trash",
            "riffle.empty_spam",
            "riffle.rule_from_message",
        ]
        .contains(&id)
        {
            Category::Triage
        } else {
            Category::View
        }
    }
}

/// Features not in M1: their items are hidden everywhere (REQ-MNU-08).
pub const UNSHIPPED: [&str; 4] = ["riffle.snooze", "riffle.go_to.snoozed", "riffle.send_later", "riffle.redirect"];

/// Commands that operate a transient surface and are not listed in the palette.
fn palette_internal(id: &str) -> bool {
    id.starts_with("palette.") || id.starts_with("overlay.") || id.starts_with("autocomplete.")
}

#[derive(Clone, Debug)]
pub struct CommandInfo {
    pub id: String,
    pub title: String,
    pub aliases: Vec<&'static str>,
    pub category: Category,
}

impl CommandInfo {
    pub fn hidden(&self) -> bool {
        UNSHIPPED.contains(&self.id.as_str())
    }
    pub fn in_palette(&self) -> bool {
        !self.hidden() && !palette_internal(&self.id)
    }
}

/// 09 "Command palette": other clients' vocabulary (REQ-KEY-11).
pub fn aliases(id: &str) -> Vec<&'static str> {
    match id {
        "riffle.done" => vec!["archive"],
        "riffle.snooze" => vec!["remind", "later"],
        "riffle.trash" => vec!["trash", "delete"],
        "riffle.view.metadata" => vec!["headers"],
        "riffle.view.raw_source" => vec!["source"],
        "riffle.go_to.inbox" => vec!["inbox", "important"],
        "riffle.go_to.attachments" => vec!["files"],
        "riffle.classify.critical" | "riffle.classify.important" | "riffle.classify.notification" | "riffle.classify.marketing" => {
            vec!["reclassify", "class"]
        }
        _ => vec![],
    }
}

fn clean_title(s: &str) -> String {
    let mut t = s.replace("*(Later)*", "").replace('*', "").replace('`', "");
    if let Some(i) = t.find(" (") {
        if !t.starts_with('(') {
            t.truncate(i);
        }
    }
    t.replace(" ▸ ", " › ").trim().to_string()
}

/// Menu item names from 11's menu-bar tables, first occurrence per command.
fn menu_titles() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for t in spec::tables(spec::SPEC_11) {
        let (Some(ic), Some(cc)) = (t.col("Item"), t.col("Command")) else { continue };
        for r in &t.rows {
            let item = r[ic].trim();
            if item == "—" || item.starts_with('*') {
                continue;
            }
            for cmd in spec::code_spans(&r[cc]) {
                if cmd.contains('.') && !out.contains_key(&cmd) && !cmd.contains('*') && spec::code_spans(&r[cc]).len() == 1 {
                    out.insert(cmd, clean_title(item));
                }
            }
        }
    }
    out
}

pub fn registry() -> &'static BTreeMap<String, CommandInfo> {
    static R: OnceLock<BTreeMap<String, CommandInfo>> = OnceLock::new();
    R.get_or_init(|| {
        let menus = menu_titles();
        let mut table_titles: BTreeMap<String, String> = BTreeMap::new();
        for row in table_rows() {
            table_titles.entry(row.command.clone()).or_insert_with(|| clean_title(&row.action));
        }
        for r in marked_table(spec::SPEC_09, "registry").rows {
            table_titles.entry(unquote(&r[0])).or_insert_with(|| clean_title(&r[1]));
        }
        known_commands()
            .iter()
            .map(|id| {
                let title = menus.get(id).or_else(|| table_titles.get(id)).cloned().unwrap_or_else(|| id.clone());
                (id.clone(), CommandInfo { id: id.clone(), title, aliases: aliases(id), category: Category::of(id) })
            })
            .collect()
    })
}

pub fn info(id: &str) -> Option<&'static CommandInfo> {
    registry().get(id)
}

pub fn title(id: &str) -> String {
    info(id).map(|c| c.title.clone()).unwrap_or_else(|| id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_prefer_menu_names() {
        assert_eq!(title("riffle.view.raw_source"), "Raw Source");
        assert_eq!(title("riffle.send_and_done"), "Send and Done");
        assert_eq!(title("riffle.done"), "Done");
    }
}
