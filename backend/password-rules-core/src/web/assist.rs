//! Help while writing, for the pages' editor.

use alloc::string::{String, ToString};

use serde_json::json;
use wasm_bindgen::prelude::*;

use crate::assist::Assist;

/// A script being written. Every place is an offset as JavaScript counts,
/// and every answer is JSON (`losos-editor-core`).
#[wasm_bindgen]
#[derive(Debug)]
pub struct Draft {
    script: String,
}

#[wasm_bindgen]
impl Draft {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(script: String) -> Draft {
        Draft { script }
    }

    #[must_use]
    pub fn offers(&self, at: usize) -> Option<String> {
        Some(Assist::new(&self.script).offers(at)?.json())
    }

    #[must_use]
    pub fn hover(&self, at: usize) -> Option<String> {
        Some(Assist::new(&self.script).hover(at)?.json())
    }

    #[must_use]
    pub fn call(&self, at: usize) -> Option<String> {
        Some(Assist::new(&self.script).call(at)?.json())
    }

    /// Where a flaw is: `[from, to]`.
    #[must_use]
    pub fn mark(&self, line: usize, column: usize) -> String {
        let range = Assist::new(&self.script).mark(line, column);
        json!([range.start, range.end]).to_string()
    }
}
