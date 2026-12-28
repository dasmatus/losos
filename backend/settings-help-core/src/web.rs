//! Help as the admin pages load it. Every place is an offset as JavaScript
//! counts, and every answer is JSON (`losos-editor-core`).

use alloc::{
    boxed::Box,
    string::{String, ToString},
    sync::Arc,
    vec::Vec,
};
use core::fmt;

use losos_editor_core::{Flaw, Language};
use losos_state_core::{
    options::{Alias, OptionsDoc},
    overrides::Overrides,
};
use wasm_bindgen::prelude::*;

use crate::{Command, JsonFile, NixFile, Reach};

/// A text being written.
#[wasm_bindgen]
pub struct Draft {
    text: Box<dyn Language>,
}

impl fmt::Debug for Draft {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Draft").finish_non_exhaustive()
    }
}

#[wasm_bindgen]
impl Draft {
    /// A JSON file.
    #[must_use]
    pub fn json(text: String) -> Draft {
        Draft {
            text: Box::new(JsonFile::new(text)),
        }
    }

    /// The command of a job.
    #[must_use]
    pub fn shell(text: String) -> Draft {
        Draft {
            text: Box::new(Command::new(text)),
        }
    }

    #[must_use]
    pub fn offers(&self, at: usize) -> Option<String> {
        Some(self.text.offers(at)?.json())
    }

    #[must_use]
    pub fn hover(&self, at: usize) -> Option<String> {
        Some(self.text.hover(at)?.json())
    }

    #[must_use]
    pub fn call(&self, at: usize) -> Option<String> {
        Some(self.text.call(at)?.json())
    }

    #[must_use]
    pub fn flaws(&self) -> String {
        Flaw::json(&self.text.flaws())
    }
}

/// The options of this box, read once for every text about them.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Settings {
    options: Arc<OptionsDoc>,
}

#[wasm_bindgen]
impl Settings {
    /// `document` is what `GET /api/options` answers.
    ///
    /// # Errors
    /// When it is not a document this build reads.
    #[wasm_bindgen(constructor)]
    pub fn new(document: &str) -> Result<Settings, JsError> {
        let options = OptionsDoc::parse(document);
        let options = options.map_err(|why| JsError::new(&why.to_string()))?;
        Ok(Settings {
            options: Arc::new(options),
        })
    }

    /// The text of an `overrides.nix`.
    #[must_use]
    pub fn read(&self, text: String) -> Draft {
        Draft {
            text: Box::new(NixFile::new(self.options.clone(), text, Reach::Whole)),
        }
    }

    /// What a text sets, as JSON pairs of an option's name of today and its
    /// value as Nix writes it.
    #[must_use]
    pub fn assignments(text: &str) -> String {
        let set = Overrides::new(text).assignments().into_iter();
        let set: Vec<(String, String)> = set
            .map(|(name, raw)| (Alias::canonical(&name).into(), raw))
            .collect();
        serde_json::json!(set).to_string()
    }
}
