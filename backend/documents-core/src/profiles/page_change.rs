//! A change to a person's own profile page.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;
use serde_json::Value;

use super::{Accolade, Limit, Line, Page, Showcase, Words};
use crate::sent::Sent;

/// `POST /api/account/page`'s body. What is absent stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageChange {
    accolades: Option<Vec<Accolade>>,
    words: Option<Words>,
    showcases: Option<Vec<Showcase>>,
}

impl Accolade {
    fn checked(self) -> Result<Accolade, String> {
        let emblem = Line::checked(self.emblem(), Limit::Emblem, "an accolade's emoji")?;
        let wordy = |letter: char| letter.is_ascii_alphabetic() || letter.is_whitespace();
        if emblem.is_empty() || emblem.chars().any(wordy) {
            return Err("an accolade starts with one emoji".into());
        }
        let title = Line::checked(self.title(), Limit::Title, "an accolade's words")?;
        if title.is_empty() {
            return Err("say what the accolade is for".into());
        }
        let note = Line::checked(self.note(), Limit::Note, "an accolade's story")?;
        Ok(Accolade::build()
            .emblem(emblem)
            .title(title)
            .note(note)
            .done())
    }
}

impl Words {
    fn checked(self) -> Result<Words, String> {
        let title = Line::checked(self.title(), Limit::Title, "the title")?;
        let body = self.body().replace("\r\n", "\n").trim().to_owned();
        let hidden = |letter: char| letter.is_control() && letter != '\n';
        if body.chars().count() > Limit::Words.size() || body.chars().any(hidden) {
            return Err(format!(
                "your own words are plain text of at most {} characters",
                Limit::Words.size()
            ));
        }
        Ok(Words::new(title, body))
    }
}

impl PageChange {
    /// Read a change out of a request body, or the sentence saying why not.
    /// # Errors
    /// When the body has another shape.
    pub fn parse(body: &Value) -> Result<PageChange, String> {
        Sent::read(body.clone()).map_err(|why| {
            format!(
                r#"body must be JSON: {{"accolades": [{{"emblem", "title", "note"}}], "words": {{"title", "body"}}, "showcases": ["accolades"|"words"|"forum"|"repos"]}}, every field optional ({why})"#
            )
        })
    }

    /// The same change, tidied and within the limits.
    /// # Errors
    /// The sentence saying which part does not fit.
    pub fn checked(self) -> Result<PageChange, String> {
        let most = Limit::Accolades.size();
        if self.accolades.as_ref().is_some_and(|all| all.len() > most) {
            return Err(format!("a page holds {most} accolades"));
        }
        let twice = |all: &Vec<Showcase>| (1..all.len()).any(|at| all[..at].contains(&all[at]));
        if self.showcases.as_ref().is_some_and(twice) {
            return Err("each part is on the page once".into());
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

    pub(super) fn apply(self, page: &mut Page) {
        if let Some(accolades) = self.accolades {
            page.set_accolades(accolades);
        }
        if let Some(words) = self.words {
            page.set_words(words);
        }
        if let Some(showcases) = self.showcases {
            page.set_showcases(showcases);
        }
    }
}
