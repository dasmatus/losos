//! The box's own handbook in a turn. Its text is public, so the mesh's head
//! may read it too, and an answer made from it is still made from public data.

use std::path::Path;

use losos_ai_core::tag::small_talk::SmallTalk;
use losos_handbook_core::{Found, Handbook, Language};

/// What one turn reads of the handbook.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(found), new)]
pub(super) struct TagHandbook(Option<Found>);

impl TagHandbook {
    /// The parts that belong to `question`, in `lang` first. Nothing when
    /// the box carries no handbook.
    pub(super) fn for_question(question: &str, lang: &str) -> Self {
        std::env::var_os("LOSOS_HANDBOOK_PASSAGES")
            .filter(|folder| !folder.is_empty() && !SmallTalk::is(question))
            .map_or_default(|folder| Self::in_folder(Path::new(&folder), question, lang))
    }

    fn in_folder(folder: &Path, question: &str, lang: &str) -> Self {
        Self(Handbook::first(question, Language::of(lang), |language| {
            let path = folder.join(language.file());
            std::fs::read(&path)
                .inspect_err(|why| tracing::warn!(%why, ?path, "the handbook could not be read"))
                .ok()
        }))
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    /// `system` with what was found below it.
    pub(super) fn under(&self, system: &str) -> String {
        match &self.0 {
            Some(found) => format!("{system}\n{}\n\n{}", Found::rule(), found.material()),
            None => system.to_string(),
        }
    }

    /// The line under an answer in a room that links the pages it read.
    pub(super) fn links(&self) -> String {
        self.0.as_ref().map_or_default(Found::links)
    }
}

#[cfg(test)]
mod tests;
