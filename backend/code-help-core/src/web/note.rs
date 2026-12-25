//! Notes and wiki pages, as the admin pages load them.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_cloud_core::notes::scan::Scanned;
use losos_editor_core::Language;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use crate::note::Spot;
use crate::{Page, Vault};

/// What the page knows, in the JSON it hands over. All of it may be missing.
#[derive(Debug, Default)]
struct Known {
    json: Value,
}

impl Known {
    fn list(&self, name: &str) -> impl Iterator<Item = &Value> {
        self.json[name].as_array().into_iter().flatten()
    }

    fn texts<'a>(values: impl Iterator<Item = &'a Value>) -> Vec<String> {
        let texts = values.filter_map(Value::as_str);
        texts.map(ToString::to_string).collect()
    }
}

impl Vault for Known {
    /// `[{"path", "aliases"}]`
    fn pages(&self) -> Vec<Page> {
        let pages = self.list("pages").filter_map(|page| {
            let aliases = page["aliases"].as_array().into_iter().flatten();
            let path = page["path"].as_str()?.to_string();
            Some(Page::new(path, Known::texts(aliases)))
        });
        pages.collect()
    }

    fn files(&self) -> Vec<String> {
        Known::texts(self.list("files"))
    }

    /// Those in `tags`, and those written in the pieces of `texts`.
    fn tags(&self) -> Vec<String> {
        let mut tags = Known::texts(self.list("tags"));
        for text in Known::texts(self.list("texts")) {
            tags.extend(Scanned::note(&text, |_| None).tags().iter().cloned());
        }
        tags
    }

    /// The one text the page fetched for this answer.
    fn text(&self, _target: &str) -> Option<String> {
        self.json["target"].as_str().map(ToString::to_string)
    }
}

/// A note, or a page of a wiki when `folder` says which one it is in.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Note {
    text: String,
    folder: Option<String>,
}

#[wasm_bindgen]
impl Note {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(text: String, folder: Option<String>) -> Note {
        Note { text, folder }
    }

    fn with(&self, known: Known) -> crate::Note<Known> {
        let text = self.text.clone();
        match &self.folder {
            Some(folder) => crate::Note::wiki(text, folder.clone(), known),
            None => crate::Note::new(text, known),
        }
    }

    /// What is being written at a place, so the page knows what to fetch:
    /// `{"link"}`, `{"heading": target}` or `{"tag": typed}`.
    #[must_use]
    pub fn spot(&self, at: usize) -> Option<String> {
        let spot = match self.with(Known::default()).spot(at)? {
            Spot::Link { .. } => json!({ "link": true }),
            Spot::Heading { target, .. } => json!({ "heading": target }),
            Spot::Tag { typed, .. } => json!({ "tag": typed }),
        };
        Some(spot.to_string())
    }

    /// `known` is `{"pages", "files", "tags", "texts", "target"}`.
    #[must_use]
    pub fn offers(&self, at: usize, known: &str) -> Option<String> {
        let json = serde_json::from_str(known).unwrap_or_default();
        Some(self.with(Known { json }).offers(at)?.json())
    }
}
