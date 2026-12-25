//! Help while writing, for the pages' editor.

use alloc::string::{String, ToString};

use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

use crate::assist::{Assist, Word};

/// A script being written. Every place is an offset as JavaScript counts,
/// and every answer is JSON, `null` where there is nothing to show.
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

    /// `{"from", "offers": [{"name", "sort", "shape", "snippet", "word"}]}`.
    #[must_use]
    pub fn offers(&self, at: usize) -> String {
        let found = Assist::new(&self.script).offers(at).map(|found| {
            let offers = found.offers().iter().map(|offer| {
                json!({
                    "name": offer.name(),
                    "sort": offer.sort().name(),
                    "shape": offer.shape(),
                    "snippet": offer.snippet(),
                    "word": offer.word().map(Word::name),
                })
            });
            json!({ "from": found.range().start, "offers": offers.collect::<Value>() })
        });
        json!(found).to_string()
    }

    /// `{"from", "to", "shape", "word"}`.
    #[must_use]
    pub fn hover(&self, at: usize) -> String {
        let found = Assist::new(&self.script).hover(at).map(|found| {
            json!({
                "from": found.range().start,
                "to": found.range().end,
                "shape": found.shape(),
                "word": found.word().map(Word::name),
            })
        });
        json!(found).to_string()
    }

    /// `{"at", "name", "takes": […], "gives", "argument"}`.
    #[must_use]
    pub fn call(&self, at: usize) -> String {
        let found = Assist::new(&self.script).call(at).map(|call| {
            let word = call.word();
            json!({
                "at": call.at(),
                "name": word.name(),
                "takes": word.takes(),
                "gives": word.gives().name(),
                "argument": call.argument(),
            })
        });
        json!(found).to_string()
    }

    /// Where a flaw is: `[from, to]`.
    #[must_use]
    pub fn mark(&self, line: usize, column: usize) -> String {
        let range = Assist::new(&self.script).mark(line, column);
        json!([range.start, range.end]).to_string()
    }
}
