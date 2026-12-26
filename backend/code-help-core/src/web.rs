//! Help as the admin pages load it. Every place is an offset as JavaScript
//! counts, and every answer is JSON (`losos-editor-core`).

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Flaw, Language};
use wasm_bindgen::prelude::*;

use crate::Format;

mod blocks;
mod note;

/// An expression being written.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Expression {
    expression: crate::Expression,
}

/// A file being written.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Draft {
    draft: crate::Draft,
}

#[wasm_bindgen]
impl Draft {
    /// `format` is one [`Format::named`] knows, and `files` the names of the
    /// files beside this one, one a line.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(format: &str, text: String, files: &str) -> Draft {
        let format = Format::named(format).unwrap_or(Format::Css);
        let files: Vec<String> = files.lines().map(ToString::to_string).collect();
        Draft {
            draft: crate::Draft::new(format, text, files),
        }
    }

    #[must_use]
    pub fn offers(&self, at: usize) -> Option<String> {
        Some(self.draft.offers(at)?.json())
    }

    #[must_use]
    pub fn hover(&self, at: usize) -> Option<String> {
        Some(self.draft.hover(at)?.json())
    }

    #[must_use]
    pub fn call(&self, at: usize) -> Option<String> {
        Some(self.draft.call(at)?.json())
    }

    #[must_use]
    pub fn flaws(&self) -> String {
        Flaw::json(&self.draft.flaws())
    }
}

#[wasm_bindgen]
impl Expression {
    /// `reading` is the name of one, and `items` the expression of the list
    /// this one is written for each item of.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(text: String, reading: String, items: Option<String>) -> Expression {
        Expression {
            expression: crate::Expression::new(text, reading, items),
        }
    }

    #[must_use]
    pub fn offers(&self, at: usize) -> Option<String> {
        Some(self.expression.offers(at)?.json())
    }

    #[must_use]
    pub fn hover(&self, at: usize) -> Option<String> {
        Some(self.expression.hover(at)?.json())
    }

    #[must_use]
    pub fn call(&self, at: usize) -> Option<String> {
        Some(self.expression.call(at)?.json())
    }

    #[must_use]
    pub fn flaws(&self) -> String {
        Flaw::json(&self.expression.flaws())
    }
}
