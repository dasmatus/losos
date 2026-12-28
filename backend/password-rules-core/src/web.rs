//! The language as the admin pages load it: texts in, JSON out.

use alloc::string::{String, ToString};

use serde_json::json;
use wasm_bindgen::prelude::*;

mod assist;

use crate::examples::Example;
use crate::flaw::Flaw;
use crate::program::Program;
use crate::setting::Setting;

/// A script, read once and run for every keystroke.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Rules {
    read: Result<Program, Flaw>,
}

#[wasm_bindgen]
impl Rules {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(script: &str) -> Rules {
        Rules {
            read: Program::read(script),
        }
    }

    /// `{"rules": [{"says", "kept"}]}`, or `{"flaw": {"line", "column",
    /// "says"}}`.
    /// `now` is in seconds since 1970.
    #[must_use]
    pub fn judge(&self, password: &str, name: &str, now: u32) -> String {
        let setting = Setting::new(name, u64::from(now));
        let answer = match &self.read {
            Ok(program) => program.judge(password, setting),
            Err(flaw) => Err(flaw.clone()),
        };
        match answer {
            Ok(rules) => json!({ "rules": rules }).to_string(),
            Err(flaw) => {
                json!({ "flaw": { "line": flaw.line(), "column": flaw.column(), "says": flaw.says() } }).to_string()
            }
        }
    }

    /// An example under a sentence of the page's own, or nothing for an id
    /// this version does not know.
    #[must_use]
    pub fn example(id: &str, says: &str) -> Option<String> {
        Example::named(id).map(|example| example.script(says))
    }
}
