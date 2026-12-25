//! What a person set on their profile.

use alloc::string::String;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{Accent, Kind, Page, Stored};

/// What a person set on their profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(pronouns, about, picture, banner, page),
    copy(accent),
    set(pronouns, about, accent, page),
    edit(page),
    take(page)
)]
pub struct Profile {
    #[serde(default)]
    pronouns: String,
    #[serde(default)]
    about: String,
    /// `None`: the colour [`Accent::of_name`] gives them.
    #[serde(default)]
    accent: Option<Accent>,
    #[serde(default)]
    picture: Option<Stored>,
    #[serde(default)]
    banner: Option<Stored>,
    #[serde(default)]
    page: Page,
}

impl Profile {
    pub(super) fn slot(&mut self, kind: Kind) -> &mut Option<Stored> {
        match kind {
            Kind::Picture => &mut self.picture,
            Kind::Banner => &mut self.banner,
        }
    }

    #[must_use]
    pub fn stored(&self, kind: Kind) -> Option<&Stored> {
        match kind {
            Kind::Picture => self.picture.as_ref(),
            Kind::Banner => self.banner.as_ref(),
        }
    }

    /// The profile as every page shows it, for the person who signs in as
    /// `name`. An empty `display` falls back to that name.
    #[must_use]
    pub fn render(&self, name: &str, display: &str, role: &str) -> Value {
        let display = match display.trim() {
            "" => name,
            shown => shown,
        };
        let url = |kind: Kind| self.stored(kind).map(|stored| stored.url(name, kind));
        json!({
            "name": name,
            "displayName": display,
            "pronouns": self.pronouns,
            "about": self.about,
            "accent": self.accent.unwrap_or_else(|| Accent::of_name(name)).as_str(),
            "accentChosen": self.accent.is_some(),
            "picture": url(Kind::Picture),
            "banner": url(Kind::Banner),
            "role": role,
            "page": self.page,
        })
    }
}
