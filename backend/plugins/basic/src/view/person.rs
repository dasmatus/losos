//! The signed-in person the frame draws, made from GET /api/me
//! (losos_page::person's card shows them at the sidebar's foot).

use super::Me;
use losos_page::i18n::Messages;
use losos_page::shell::Person;

impl Me {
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
