//! The code blocks of a Markdown file, as the admin pages load them.

use alloc::string::{String, ToString};

use losos_editor_core::Language;
use serde_json::json;
use wasm_bindgen::prelude::*;

use crate::BoxCode;

#[wasm_bindgen]
#[derive(Debug)]
pub struct Blocks {
    blocks: crate::Blocks<BoxCode>,
}

#[wasm_bindgen]
impl Blocks {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(text: String) -> Blocks {
        Blocks {
            blocks: crate::Blocks::new(text, BoxCode),
        }
    }

    /// The code around a place: `{"language", "from", "to"}`.
    #[must_use]
    pub fn code(&self, at: usize) -> Option<String> {
        let (language, code) = self.blocks.code(at)?;
        let code = json!({ "language": language, "from": code.start, "to": code.end });
        Some(code.to_string())
    }

    #[must_use]
    pub fn offers(&self, at: usize) -> Option<String> {
        Some(self.blocks.offers(at)?.json())
    }

    #[must_use]
    pub fn hover(&self, at: usize) -> Option<String> {
        Some(self.blocks.hover(at)?.json())
    }

    #[must_use]
    pub fn call(&self, at: usize) -> Option<String> {
        Some(self.blocks.call(at)?.json())
    }
}
