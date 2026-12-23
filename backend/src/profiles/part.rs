//! What a moderator can take off someone else's profile.

use super::{Kind, Page, Profile, Profiles};
use std::sync::PoisonError;

/// One of the two pictures, or everything written on the profile page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Image(Kind),
    Accolades,
}

impl Part {
    pub(crate) fn parse(said: &str) -> Option<Part> {
        match said {
            "accolades" => Some(Part::Accolades),
            other => Kind::parse(other).map(Part::Image),
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Part::Image(kind) => kind.as_str(),
            Part::Accolades => "accolades",
        }
    }
}

impl Profiles {
    /// Take `part` of `name`'s profile down.
    pub(crate) fn take_down(&self, name: &str, part: Part) -> anyhow::Result<Profile> {
        if let Part::Image(kind) = part {
            return self.remove_image(name, kind);
        }
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        let Some(profile) = doc.people.get_mut(name) else {
            return Ok(Profile::default());
        };
        profile.page = Page::default();
        let left = profile.clone();
        self.write(&doc)?;
        Ok(left)
    }
}
