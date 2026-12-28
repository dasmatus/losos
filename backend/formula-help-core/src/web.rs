//! Help as the admin pages load it. Every place is an offset as JavaScript
//! counts, and every answer is JSON (`losos-editor-core`).

use alloc::{boxed::Box, string::String};
use core::fmt;

use losos_editor_core::{Flaw, Language};
use wasm_bindgen::prelude::*;

use crate::{Sheet, Table, Tex};

/// A formula being written.
#[wasm_bindgen]
pub struct Formula {
    formula: Box<dyn Language>,
}

impl fmt::Debug for Formula {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Formula({})", self.formula.fence())
    }
}

#[wasm_bindgen]
impl Formula {
    /// A cell's, with the sheet as [`Table::read`] reads it.
    #[must_use]
    pub fn sheet(text: String, table: &str) -> Formula {
        Formula {
            formula: Box::new(Sheet::new(text, Table::read(table))),
        }
    }

    #[must_use]
    pub fn tex(text: String) -> Formula {
        Formula {
            formula: Box::new(Tex::new(text)),
        }
    }

    #[must_use]
    pub fn offers(&self, at: usize) -> Option<String> {
        Some(self.formula.offers(at)?.json())
    }

    #[must_use]
    pub fn hover(&self, at: usize) -> Option<String> {
        Some(self.formula.hover(at)?.json())
    }

    #[must_use]
    pub fn call(&self, at: usize) -> Option<String> {
        Some(self.formula.call(at)?.json())
    }

    #[must_use]
    pub fn flaws(&self) -> String {
        Flaw::json(&self.formula.flaws())
    }
}
