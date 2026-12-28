//! The sidebar's Settings group: every pane this person may open.

use super::Me;
use alloc::{string::ToString, vec::Vec};
use losos_page::i18n::Messages;
use losos_page::icons;
use losos_page::shell::{self, NavEntry};

impl Me {
    /// Settings, with its panes as `leaf` draws them; none when this person
    /// may open no pane.
    pub(super) fn settings_entry(
        &self,
        messages: &Messages,
        leaf: impl Fn(&str) -> NavEntry,
    ) -> Option<NavEntry> {
        let m = messages;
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
            "backup",
            "about",
            "reset",
        ]
        .into_iter()
        .filter(|id| self.pane_open(id))
        .map(leaf)
        .collect();
        (!settings.is_empty()).then(|| {
            NavEntry::build()
                .key("settings".to_string())
                .href(None)
                .rail_href(Some(shell::href("/settings")))
                .label(m.t("shell.nav.settings"))
                .glyph(icons::SETTINGS_01)
                .current(false)
                .children(settings)
                .done()
        })
    }
}
