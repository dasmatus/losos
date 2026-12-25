//! What an editor is told, at a `|` in a file.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Language, Offer};

use crate::{Kind, YamlFile};

mod checks;
mod cloud_init;
mod compose;
mod expressions;
mod kinds;
mod reader;
mod workflows;

/// A file with a `|` where the cursor stands.
struct Written {
    file: YamlFile,
    text: String,
    at: usize,
}

impl Written {
    fn new(kind: Kind, text: &str) -> Written {
        let (before, after) = text.split_once('|').unwrap_or((text, ""));
        Written {
            at: before.encode_utf16().count(),
            ..Written::whole(kind, &(before.to_string() + after))
        }
    }

    /// A file in which `|` is itself.
    fn whole(kind: Kind, text: &str) -> Written {
        Written {
            file: YamlFile::new(kind, text.to_string()),
            text: text.to_string(),
            at: 0,
        }
    }

    fn offers(&self) -> Vec<Offer> {
        let offers = self.file.offers(self.at);
        offers.map_or_default(|offers| offers.offers().clone())
    }

    fn names(&self) -> Vec<String> {
        let offers = self.offers();
        offers.iter().map(|offer| offer.name().clone()).collect()
    }

    /// What choosing a suggestion writes.
    fn writes(&self, name: &str) -> Option<String> {
        let mut offers = self.offers().into_iter();
        let offer = offers.find(|offer| offer.name() == name)?;
        Some(offer.snippet().clone())
    }

    fn has(&self, name: &str) -> bool {
        self.writes(name).is_some()
    }

    /// The word the suggestions replace.
    fn replaced(&self) -> Option<String> {
        let range = self.file.offers(self.at)?.range().clone();
        let place = self.file.place();
        Some(self.text[place.byte(range.start)..place.byte(range.end)].to_string())
    }

    /// The word at the cursor, how it is written and what is said of it.
    fn hover(&self) -> Option<(String, Option<String>)> {
        let hover = self.file.hover(self.at)?;
        Some((hover.shape().clone(), hover.about().clone()))
    }

    /// The marked letters, each with what is said about them.
    fn flaws(&self) -> Vec<(String, String)> {
        let place = self.file.place();
        let flaws = self.file.flaws();
        let flaws = flaws.iter().map(|flaw| {
            let range = place.byte(flaw.range().start)..place.byte(flaw.range().end);
            let mut says = flaw.says().replace("yamlHelp.flaw.", "");
            for (_, hole) in flaw.holes() {
                says = says + " " + hole;
            }
            (self.text[range].to_string(), says)
        });
        flaws.collect()
    }

    fn says(&self) -> Vec<String> {
        self.flaws().into_iter().map(|(_, says)| says).collect()
    }
}
