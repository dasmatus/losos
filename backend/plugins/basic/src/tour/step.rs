//! The tour's steps, in the sidebar's order (admin-ui/app/src/tour/steps.ts).

use super::facts::{Audience, Facts, Feature};
use losos_page::icons;

/// One step of the tour, in the sidebar's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Overview,
    Welcome,
    Apps,
    Together,
    Repos,
    Storage,
    Mesh,
    Lend,
    Chat,
    ByName,
    Builder,
    Profile,
    SignIn,
    People,
    History,
    About,
    Again,
}

impl Step {
    #[must_use]
    pub fn every() -> [Step; 17] {
        use Step::{
            About, Again, Apps, Builder, ByName, Chat, History, Lend, Mesh, Overview, People,
            Profile, Repos, SignIn, Storage, Together, Welcome,
        };
        [
            Overview, Welcome, Apps, Together, Repos, Storage, Mesh, Lend, Chat, ByName, Builder,
            Profile, SignIn, People, History, About, Again,
        ]
    }

    /// Its name in the catalogue: `tour.<key>.title` and `tour.<key>.body`.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Step::Overview => "overview",
            Step::Welcome => "welcome",
            Step::Apps => "apps",
            Step::Together => "together",
            Step::Repos => "repos",
            Step::Storage => "storage",
            Step::Mesh => "mesh",
            Step::Lend => "lend",
            Step::Chat => "chat",
            Step::ByName => "byName",
            Step::Builder => "builder",
            Step::Profile => "profile",
            Step::SignIn => "signIn",
            Step::People => "people",
            Step::History => "history",
            Step::About => "about",
            Step::Again => "again",
        }
    }

    /// Whether it is in this person's tour on this box.
    #[must_use]
    pub fn shown(self, audience: Audience, facts: &Facts) -> bool {
        let owner = audience == Audience::Owner;
        match self {
            Step::Overview
            | Step::Apps
            | Step::Storage
            | Step::Mesh
            | Step::History
            | Step::About => owner,
            Step::Welcome | Step::Again => !owner,
            Step::Together => facts.has(Feature::Office),
            Step::Repos => facts.has(Feature::Repos),
            Step::Chat => facts.has(Feature::Chat),
            Step::Profile => facts.has(Feature::Profile),
            Step::Lend => owner && facts.has(Feature::Lend),
            Step::ByName => owner && facts.has(Feature::ByName),
            Step::Builder => owner && facts.has(Feature::Builder),
            Step::People => owner && facts.has(Feature::People),
            Step::SignIn => !owner && facts.has(Feature::SignIn),
        }
    }

    /// Where it lives, as the script page's address, and its sidebar glyph.
    #[must_use]
    pub fn place(self) -> Option<(&'static str, &'static str)> {
        match self {
            Step::Overview | Step::Welcome => Some(("/", icons::HOME_01)),
            Step::Apps => Some(("/apps", icons::LAYOUT_GRID)),
            Step::Together => Some(("/office", icons::DOC_01)),
            Step::Repos => Some(("/repos", icons::GIT_BRANCH)),
            Step::Storage => Some(("/storage", icons::HARD_DRIVE)),
            Step::Mesh => Some(("/mesh", icons::SHARE_08)),
            Step::Lend => Some(("/settings/market", icons::SHOPPING_CART_01)),
            Step::Chat => Some(("/chat", icons::BUBBLE_CHAT)),
            Step::ByName => Some(("/settings/network", icons::GLOBE_02)),
            Step::Builder => Some(("/settings/look", icons::PAINT_BOARD)),
            Step::Profile | Step::SignIn => Some(("/settings/account", icons::USER_CIRCLE)),
            Step::People => Some(("/settings/users", icons::USER_MULTIPLE)),
            Step::History => Some(("/settings/history", icons::GIT_COMMIT)),
            Step::About => Some(("/settings/about", icons::INFORMATION_CIRCLE)),
            Step::Again => None,
        }
    }
}
