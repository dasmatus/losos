//! The signed-in person as the frame draws them: who they are
//! ([`Person`], made from GET /api/me by [`Me::person`]) and the card at
//! the sidebar's foot, with their banner blurred behind it.

use crate::html::{el, Html};
use crate::i18n::Messages;
use crate::nav::Me;

/// Who is signed in, as the top bar shows them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Person {
    pub label: String,
    pub tip: String,
    /// The avatar's letter; `None` draws the person outline (the spare key).
    pub initial: Option<String>,
    /// components/person.tsx's colour name.
    pub accent: Option<String>,
    /// The colour they picked for themselves, which is also the page's
    /// accent (`data-person-accent` on `<html>`, lib/person-accent.ts);
    /// `None` keeps the box's teal.
    pub page_accent: Option<String>,
    /// The profile picture's address, when they have one.
    pub picture: Option<String>,
    /// The banner's address, drawn blurred behind the sidebar's card.
    pub banner: Option<String>,
    /// Whether "Your account" is in their menu.
    pub account: bool,
    /// The second line under the name in the sidebar's foot: the sign-in name.
    pub subtitle: Option<String>,
}

impl Person {
    /// Behind the sidebar's card: the banner blurred, over their colour's
    /// wash, under a veil of the surface (components/person-menu.tsx's
    /// `CardBackdrop`). Gone on the narrow rail.
    #[must_use]
    pub fn card_backdrop(&self) -> Html {
        el("span")
            .attr("aria-hidden", "true")
            .attr("data-slot", "person-card-backdrop")
            .attr_opt("data-accent", self.accent.as_deref())
            .class("absolute inset-0 -z-10 bg-person-wash group-data-[collapsible=icon]/sidebar:hidden")
            .child(self.banner.as_deref().map(|src| {
                Html::from(
                    el("img")
                        .attr("src", src)
                        .attr("alt", "")
                        .attr("data-testid", "person-card-banner")
                        .class("absolute inset-0 size-full scale-125 object-cover blur-md"),
                )
            }))
            .child(el("span").class("absolute inset-0 bg-surface/60 transition-colors duration-150 group-hover/person:bg-surface/45 group-open/person:bg-surface/45"))
            .into()
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Locale;
    use crate::icons;
    use crate::shell::tests::frame_with;
    use crate::shell::{person_menu, Assets, Prefs};

    #[test]
    fn person_card_has_the_banner_behind_it_and_no_arrow() {
        let m = Messages::from_pairs(Locale::En, &[]);
        let assets = Assets::default();
        let prefs = Prefs::default();
        let person = Person {
            label: "Eve".into(),
            tip: "tip".into(),
            initial: Some("E".into()),
            accent: Some("rose".into()),
            banner: Some("/api/profiles/eve/banner?v=2".into()),
            ..Person::default()
        };
        let f = frame_with(&m, &assets, &prefs, &[], Some(&person));
        let card = person_menu(&f, &person, true).into_string();
        assert!(card.contains("data-slot=\"person-card-backdrop\" data-accent=\"rose\""));
        assert!(card.contains("src=\"/api/profiles/eve/banner?v=2\""));
        assert!(!card.contains(icons::ARROW_DOWN_01));

        // No banner: the colour's wash alone, and the bar's compact menu
        // keeps its arrow and no backdrop.
        let plain = Person {
            banner: None,
            ..person.clone()
        };
        let card = person_menu(&f, &plain, true).into_string();
        assert!(card.contains("person-card-backdrop"));
        assert!(!card.contains("person-card-banner"));
        let bar = person_menu(&f, &person, false).into_string();
        assert!(!bar.contains("person-card-backdrop"));
        assert!(bar.contains(icons::ARROW_DOWN_01));
    }
}
