//! The handbook as its build writes it: pages, each cut into passages.

use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

use crate::rank::Ranking;
use crate::{Found, Language};

/// A few paragraphs of one page, under the heading they stand below.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Passage {
    /// Empty for what a page says before its first heading.
    heading: String,
    /// The heading's own address on the page.
    id: String,
    text: String,
}

/// One page.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Page {
    title: String,
    /// Below `/handbook/`, with the language in front: `sk/manual/backup/`.
    path: String,
    passages: Vec<Passage>,
}

/// The handbook in one language.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(pages))]
pub struct Handbook {
    pages: Vec<Page>,
}

impl Handbook {
    /// Read what `handbook/scripts/passages.ts` wrote.
    ///
    /// # Errors
    /// When it is not that.
    pub fn read(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(bytes)
    }

    /// The parts that answer `question`, or `None` when it is about something
    /// else: a small model believes whatever it is given.
    #[must_use]
    pub fn find(&self, question: &str, language: Language) -> Option<Found> {
        Ranking::of(self, question, language).found()
    }

    /// The first language that has an answer, in the order asked for. `open`
    /// gives a language's file, so one that is not needed is not read.
    #[must_use]
    pub fn first(
        question: &str,
        preferred: Language,
        open: impl Fn(Language) -> Option<Vec<u8>>,
    ) -> Option<Found> {
        preferred
            .then_the_others()
            .into_iter()
            .find_map(|language| {
                let book = Self::read(&open(language)?).ok()?;
                book.find(question, language)
            })
    }
}
