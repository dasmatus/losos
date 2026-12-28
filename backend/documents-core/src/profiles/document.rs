//! Everyone's profile: `profiles.json` as it is on disk.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;

use serde::{Deserialize, Serialize};

use super::{Details, Kind, Page, PageChange, Profile, Stored};

/// A new picture's place in the document.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Replaced {
    /// The version the new picture got, which names its file.
    version: u64,
    /// The version of the picture it replaces, whose file goes last.
    old: Option<u64>,
    profile: Profile,
}

/// A picture taken off a profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Taken {
    /// The version that was there; `None` when nothing changed.
    old: Option<u64>,
    profile: Profile,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Document {
    #[serde(default)]
    people: BTreeMap<String, Profile>,
    /// The version the next picture on the box gets. It outlives the
    /// people, so a name taken again starts after the old one's pictures.
    #[serde(default = "Document::first_version", rename = "nextVersion")]
    next_version: u64,
}

impl Default for Document {
    fn default() -> Document {
        Document {
            people: BTreeMap::new(),
            next_version: Document::first_version(),
        }
    }
}

impl Document {
    fn first_version() -> u64 {
        1
    }

    /// `name`'s profile, or an empty one.
    #[must_use]
    pub fn profile(&self, name: &str) -> Profile {
        self.people.get(name).cloned().unwrap_or_default()
    }

    /// Every profile anyone has set, by name.
    #[must_use]
    pub fn into_people(self) -> BTreeMap<String, Profile> {
        self.people
    }

    /// `name`'s picture of `kind`, if `version` is the one they have.
    #[must_use]
    pub fn stored(&self, name: &str, kind: Kind, version: u64) -> Option<&Stored> {
        self.people
            .get(name)?
            .stored(kind)
            .filter(|stored| stored.version() == version)
    }

    /// Change the words and colour of `name`'s profile, with a change
    /// [`Details::checked`] returned.
    pub fn change_details(&mut self, name: &str, details: Details) -> Profile {
        let profile = self.people.entry(name.to_owned()).or_default();
        details.apply(profile);
        profile.clone()
    }

    /// Change `name`'s page, with a change [`PageChange::checked`] returned.
    pub fn change_page(&mut self, name: &str, change: PageChange) -> Profile {
        let profile = self.people.entry(name.to_owned()).or_default();
        change.apply(profile.page_mut());
        profile.clone()
    }

    /// Put `name`'s page back to an empty one. `None` when they have no
    /// profile, so there is nothing to write.
    pub fn clear_page(&mut self, name: &str) -> Option<Profile> {
        let profile = self.people.get_mut(name)?;
        profile.set_page(Page::default());
        Some(profile.clone())
    }

    /// Give `name` a new picture of `kind`, under a version never used.
    pub fn replace(&mut self, name: &str, kind: Kind, content_type: &str) -> Replaced {
        let version = self.next_version.max(Document::first_version());
        self.next_version = version + 1;
        let profile = self.people.entry(name.to_owned()).or_default();
        let old = profile
            .slot(kind)
            .replace(Stored::new(version, content_type.to_owned()));
        Replaced {
            version,
            old: old.map(|stored| stored.version()),
            profile: profile.clone(),
        }
    }

    /// Take `name`'s picture of `kind` away. Doing it twice changes nothing
    /// the second time.
    pub fn take(&mut self, name: &str, kind: Kind) -> Taken {
        let Some(profile) = self.people.get_mut(name) else {
            return Taken::default();
        };
        let old = profile.slot(kind).take();
        Taken {
            old: old.map(|stored| stored.version()),
            profile: profile.clone(),
        }
    }

    /// Forget `name`. Says whether they had a profile.
    pub fn forget(&mut self, name: &str) -> bool {
        self.people.remove(name).is_some()
    }
}
