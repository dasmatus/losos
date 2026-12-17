//! GET /api/me as the no-script pages read it: who is signed in, what they
//! may open, and how the top bar and the sidebar's foot show them.

use super::PANES;
use losos_page::i18n::Messages;
use losos_page::shell::Person;
use serde_json::Value;

/// GET /api/me, read the way lib/api.ts reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Me {
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub admin: bool,
    pub spare_key: bool,
    pub sections: Vec<String>,
    pub shared: Vec<String>,
    pub locked: bool,
    pub standalone: bool,
    pub picture: Option<String>,
    pub banner: Option<String>,
    pub accent: Option<String>,
    /// Whether they picked `accent` rather than having their name's.
    pub accent_chosen: bool,
}

impl Me {
    #[must_use]
    pub fn from_json(v: &Value) -> Me {
        let strings = |key: &str| -> Vec<String> {
            v[key]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let text = |key: &str| {
            v[key]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        Me {
            name: text("name"),
            display_name: text("displayName"),
            admin: v["admin"].as_bool().unwrap_or(false),
            spare_key: v["spareKey"].as_bool().unwrap_or(false),
            sections: strings("sections"),
            shared: strings("shared"),
            locked: v["locked"].as_array().is_some_and(|a| !a.is_empty()),
            standalone: v["standalone"].as_bool().unwrap_or(false),
            // Only an address on this box: the page's policy loads nothing else.
            picture: text("picture").filter(|p| p.starts_with('/') && !p.starts_with("//")),
            banner: text("banner").filter(|p| p.starts_with('/') && !p.starts_with("//")),
            accent: text("accent").filter(|a| a.bytes().all(|b| b.is_ascii_lowercase())),
            accent_chosen: v["accentChosen"].as_bool().unwrap_or(false),
        }
    }

    #[must_use]
    pub fn can_use(&self, section: &str) -> bool {
        self.admin || self.sections.iter().any(|s| s == section)
    }

    #[must_use]
    pub fn shares(&self, app: &str) -> bool {
        self.shared.iter().any(|s| s == app)
    }

    /// screens/settings/panes.ts's `paneOpen`.
    #[must_use]
    pub fn pane_open(&self, pane: &str) -> bool {
        if matches!(pane, "users" | "account" | "moderation") && !self.standalone {
            return false;
        }
        if pane == "account" {
            return !self.spare_key && self.can_use("account");
        }
        if self.locked {
            return false;
        }
        let section = PANES
            .iter()
            .find(|(id, _, _)| *id == pane)
            .map_or("admin", |p| p.2);
        section == "signed-in" || self.can_use(section)
    }

    /// The top bar's person (App.tsx's TopBar).
    #[must_use]
    pub fn person(&self, m: &Messages) -> Person {
        if self.spare_key {
            return Person {
                label: m.t("shell.me.spareKey"),
                tip: m.t("shell.me.spareKeyTip"),
                ..Person::default()
            };
        }
        let name = self.name.clone().unwrap_or_default();
        let label = self.display_name.clone().unwrap_or_else(|| name.clone());
        let tip = format!(
            "{} {}",
            m.tv("shell.me.signedIn", &[("name", name.as_str().into())]),
            m.t(if self.admin {
                "shell.me.admin"
            } else {
                "shell.me.limited"
            })
        );
        Person {
            initial: label.chars().next().map(|c| c.to_uppercase().collect()),
            label,
            tip,
            accent: self.accent.clone(),
            page_accent: self.accent.clone().filter(|_| self.accent_chosen),
            picture: self.picture.clone(),
            banner: self.banner.clone(),
            account: self.name.is_some(),
            subtitle: self.name.clone(),
        }
    }
}
