//! Who is signed in, read from `GET /api/me`, and what they may open.

use super::PANES;
use crate::i18n::Messages;
use crate::shell::Person;
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use serde_json::Value;

/// GET /api/me, read the way lib/api.ts reads it.
#[derive(Debug, Clone, Default, PartialEq, losos_fields::Fields)]
#[fields(
    get(name, spare_key, admin, locked, picture, accent),
    with(name, admin, spare_key)
)]
pub struct Me {
    name: Option<String>,
    display_name: Option<String>,
    admin: bool,
    spare_key: bool,
    sections: Vec<String>,
    shared: Vec<String>,
    locked: bool,
    sign_in: SignIn,
    picture: Option<String>,
    banner: Option<String>,
    accent: Option<Accent>,
}

/// Who signs people in: this box itself (`standalone` in `/api/me`), or
/// something in front of it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SignIn {
    #[default]
    Elsewhere,
    ThisBox,
}

/// A person's accent colour, and whether they picked it rather than having
/// their name's.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Accent {
    name: String,
    chosen: bool,
}

impl Me {
    #[must_use]
    pub fn from_json(json: &Value) -> Me {
        let v = json;
        let strings = |key: &str| -> Vec<String> {
            v[key].as_array().map_or_default(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(str::to_string))
                    .collect()
            })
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
            sign_in: if v["standalone"].as_bool().unwrap_or(false) {
                SignIn::ThisBox
            } else {
                SignIn::Elsewhere
            },
            // Only an address on this box: the page's policy loads nothing else.
            picture: text("picture").filter(|p| p.starts_with('/') && !p.starts_with("//")),
            banner: text("banner").filter(|p| p.starts_with('/') && !p.starts_with("//")),
            accent: text("accent")
                .filter(|a| a.bytes().all(|b| b.is_ascii_lowercase()))
                .map(|name| Accent {
                    name,
                    chosen: v["accentChosen"].as_bool().unwrap_or(false),
                }),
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
        if matches!(pane, "users" | "account" | "moderation") && self.sign_in != SignIn::ThisBox {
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
        self.can_use(section)
    }

    /// The top bar's person (App.tsx's `TopBar`).
    #[must_use]
    pub fn person(&self, messages: &Messages) -> Person {
        let m = messages;
        if self.spare_key {
            return Person::default()
                .with_label(m.t("shell.me.spareKey"))
                .with_tip(m.t("shell.me.spareKeyTip"));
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
        Person::build()
            .initial(label.chars().next().map(|c| c.to_uppercase().collect()))
            .label(label)
            .tip(tip)
            .accent(self.accent.as_ref().map(|a| a.name.clone()))
            .page_accent(
                self.accent
                    .as_ref()
                    .filter(|a| a.chosen)
                    .map(|a| a.name.clone()),
            )
            .picture(self.picture.clone())
            .banner(self.banner.clone())
            .account(self.name.is_some())
            .subtitle(self.name.clone())
            .done()
    }
}
