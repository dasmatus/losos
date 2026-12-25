//! The sidebar's Forum and Settings folds, as this person may see them.

use super::Me;
use crate::i18n::Messages;
use crate::icons;
use crate::shell::{self, NavEntry};
use alloc::{string::ToString, vec, vec::Vec};

impl Me {
    /// The Forum's fold, when it is shared: its categories, its latest
    /// topics and everyone's blogs. Their own service draws them for every
    /// browser, so the entries lead straight there, not under /basic/.
    pub(super) fn forum_entry(&self, messages: &Messages, path: &str) -> Option<NavEntry> {
        if !self.shares("forum") {
            return None;
        }
        let at = |to: &str| path == to.trim_end_matches('/') || path.starts_with(to);
        let child = |key: &str, to: &str, label: &str, glyph, current| {
            NavEntry::default()
                .with_key(key.to_string())
                .with_href(Some(to.to_string()))
                .with_label(messages.t(label))
                .with_glyph(glyph)
                .with_current(current)
        };
        let latest = path == "/forum/latest";
        let mut children = vec![
            child(
                "forum-categories",
                "/forum/",
                "forum.tab.categories",
                icons::LAYOUT_GRID,
                at("/forum/") && !latest,
            ),
            child(
                "forum-latest",
                "/forum/latest",
                "forum.tab.latest",
                icons::CLOCK_01,
                latest,
            ),
        ];
        if self.shares("blog") {
            children.push(child(
                "forum-blogs",
                "/blog/",
                "forum.tab.blogs",
                icons::PENCIL_EDIT_02,
                at("/blog/"),
            ));
        }
        Some(
            NavEntry::default()
                .with_key("forum".to_string())
                .with_href(Some("/forum/".to_string()))
                .with_rail_href(Some("/forum/".to_string()))
                .with_label(messages.t("shell.nav.forum"))
                .with_glyph(icons::USER_MULTIPLE)
                .with_children(children),
        )
    }

    /// Settings' fold: the panes this person may open, if any.
    pub(super) fn settings_entry(
        &self,
        messages: &Messages,
        leaf: impl Fn(&str) -> NavEntry,
    ) -> Option<NavEntry> {
        let settings: Vec<NavEntry> = [
            "network",
            "look",
            "hardware",
            "security",
            "account",
            "users",
            "moderation",
            "access",
            "credentials",
            "problems",
            "advanced",
            "history",
            "logs",
            "backup",
            "about",
            "reset",
        ]
        .into_iter()
        .filter(|id| self.pane_open(id))
        .map(&leaf)
        .collect();
        (!settings.is_empty()).then(|| {
            NavEntry::build()
                .key("settings".to_string())
                .href(None)
                .rail_href(Some(shell::href("/settings")))
                .label(messages.t("shell.nav.settings"))
                .glyph(icons::SETTINGS_01)
                .current(false)
                .children(settings)
                .done()
        })
    }
}
