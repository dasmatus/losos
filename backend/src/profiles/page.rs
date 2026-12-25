//! What a person makes of their own profile page: accolades they write
//! themselves, a few words of their own, and the order the page shows its
//! parts in.

use std::sync::PoisonError;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{one_line, Profile, Profiles};
use crate::people::{BadDetails, Refused};
use crate::sent::Sent;

/// How much of each a page takes, in entries or in characters.
enum Limit {
    Accolades = 24,
    Emblem = 16,
    Title = 60,
    Note = 200,
    Words = 2000,
}

/// A part of the page. One a person left out of their list is hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Showcase {
    Accolades,
    Words,
    Forum,
    Repos,
}

/// Something they are proud of, serious or not, in their own words.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accolade {
    /// One emoji, drawn as its medal.
    pub emblem: String,
    pub title: String,
    #[serde(default)]
    pub note: String,
}

/// The showcase that holds whatever they want to say.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Words {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
}

/// The page as it is kept and as every reader gets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    /// The order is theirs; the first three are on the small card.
    pub accolades: Vec<Accolade>,
    pub words: Words,
    pub showcases: Vec<Showcase>,
}

impl Default for Page {
    fn default() -> Page {
        Page {
            accolades: Vec::new(),
            words: Words::default(),
            showcases: vec![
                Showcase::Accolades,
                Showcase::Words,
                Showcase::Forum,
                Showcase::Repos,
            ],
        }
    }
}

/// `POST /api/account/page`'s body. What is absent stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PageChange {
    accolades: Option<Vec<Accolade>>,
    words: Option<Words>,
    showcases: Option<Vec<Showcase>>,
}

impl Accolade {
    fn checked(self) -> anyhow::Result<Accolade> {
        let emblem = one_line(&self.emblem, Limit::Emblem as usize, "an accolade's emoji")?;
        let wordy = |letter: char| letter.is_ascii_alphabetic() || letter.is_whitespace();
        if emblem.is_empty() || emblem.chars().any(wordy) {
            anyhow::bail!(BadDetails("an accolade starts with one emoji".into()));
        }
        let title = one_line(&self.title, Limit::Title as usize, "an accolade's words")?;
        if title.is_empty() {
            anyhow::bail!(BadDetails("say what the accolade is for".into()));
        }
        let note = one_line(&self.note, Limit::Note as usize, "an accolade's story")?;
        Ok(Accolade {
            emblem,
            title,
            note,
        })
    }
}

impl Words {
    fn checked(self) -> anyhow::Result<Words> {
        let title = one_line(&self.title, Limit::Title as usize, "the title")?;
        let body = self.body.replace("\r\n", "\n").trim().to_string();
        let hidden = |letter: char| letter.is_control() && letter != '\n';
        if body.chars().count() > Limit::Words as usize || body.chars().any(hidden) {
            anyhow::bail!(BadDetails(format!(
                "your own words are plain text of at most {} characters",
                Limit::Words as usize
            )));
        }
        Ok(Words { title, body })
    }
}

impl PageChange {
    /// Read a change out of a request body, or the sentence saying why not.
    pub(crate) fn parse(body: &Value) -> Result<PageChange, String> {
        Sent::read(body.clone()).map_err(|why| {
            format!(
                r#"body must be JSON: {{"accolades": [{{"emblem", "title", "note"}}], "words": {{"title", "body"}}, "showcases": ["accolades"|"words"|"forum"|"repos"]}}, every field optional ({why})"#
            )
        })
    }

    /// The same change, tidied and within the limits.
    fn checked(self) -> anyhow::Result<PageChange> {
        let most = Limit::Accolades as usize;
        if self.accolades.as_ref().is_some_and(|all| all.len() > most) {
            anyhow::bail!(BadDetails(format!("a page holds {most} accolades")));
        }
        let twice = |all: &Vec<Showcase>| (1..all.len()).any(|at| all[..at].contains(&all[at]));
        if self.showcases.as_ref().is_some_and(twice) {
            anyhow::bail!(BadDetails("each part is on the page once".into()));
        }
        let accolades = self
            .accolades
            .map(|all| all.into_iter().map(Accolade::checked).collect());
        Ok(PageChange {
            accolades: accolades.transpose()?,
            words: self.words.map(Words::checked).transpose()?,
            showcases: self.showcases,
        })
    }

    fn apply(self, page: &mut Page) {
        if let Some(accolades) = self.accolades {
            page.accolades = accolades;
        }
        if let Some(words) = self.words {
            page.words = words;
        }
        if let Some(showcases) = self.showcases {
            page.showcases = showcases;
        }
    }
}

impl Profiles {
    /// Change `name`'s page. `listed` says, under the store's lock, whether
    /// `name` is still on the box, as in [`Profiles::set_details`].
    pub(crate) fn set_page(
        &self,
        name: &str,
        change: PageChange,
        listed: impl FnOnce() -> anyhow::Result<bool>,
    ) -> anyhow::Result<Profile> {
        let change = change.checked()?;
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        if !listed()? {
            return Err(Refused::Unknown(name.to_string()).into());
        }
        let mut doc = self.read()?;
        let profile = doc.people.entry(name.to_string()).or_default();
        change.apply(&mut profile.page);
        let saved = profile.clone();
        self.write(&doc)?;
        Ok(saved)
    }
}

#[cfg(test)]
#[path = "tests/page.rs"]
mod tests;
