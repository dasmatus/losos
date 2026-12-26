//! What an option is, in the words of its declaration.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_state_core::options::OptionDoc;

/// What a suggested value is, by the sentence it is told with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum About {
    Default,
    Current,
}

impl About {
    pub(crate) fn all() -> [About; 2] {
        [About::Default, About::Current]
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            About::Default => "settingsHelp.nix.default",
            About::Current => "settingsHelp.nix.current",
        }
    }
}

/// The most a box beside a suggestion holds, in letters.
#[derive(Debug, Clone, Copy)]
enum Room {
    Default = 40,
    About = 320,
}

#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(super) struct Told<'a> {
    option: &'a OptionDoc,
}

impl Told<'_> {
    /// `losos.hostName: string = "losos"`.
    pub(super) fn shape(self) -> String {
        let head = format!("losos.{}: {}", self.option.name(), self.option.nix_type());
        let default = self.option.default_text().as_deref();
        let short = |text: &&str| !text.contains('\n') && text.len() <= Room::Default as usize;
        match default.filter(short) {
            Some(default) => format!("{head} = {default}"),
            None => head,
        }
    }

    /// The declaration's own words, cut after a sentence when they are long.
    pub(super) fn about(self) -> Option<String> {
        let words: Vec<&str> = self.option.description().split_whitespace().collect();
        let text = words.join(" ");
        if text.is_empty() {
            return None;
        }
        let ends = text.match_indices(". ").map(|(at, _)| at + 1);
        let end = ends.take_while(|at| *at <= Room::About as usize).last();
        let long = text.len() > Room::About as usize;
        Some(match end.filter(|_| long) {
            Some(end) => text.get(..end).unwrap_or(&text).to_string(),
            None => text,
        })
    }
}
