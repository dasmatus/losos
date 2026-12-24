//! `LosOS` Diagrams' model for the browser: a JSON Canvas document with its
//! undo history. `Diagram` is the plain Rust (what the tests drive);
//! `DiagramCore` is its wasm-bindgen face, strings in and JSON text out.
//! README.md is the contract.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec::Vec;

mod align;
mod arrange;
mod arrows;
mod bounds;
mod cards;
mod diagram;
mod document;
mod elbows;
mod fail;
mod fields;
mod file;
mod fragment;
mod geom;
mod history;
mod input;
mod model;
mod pieces;
mod shared;
mod style;
mod templates;
mod weight;
mod write;

use diagram::Diagram;
use fail::{Answer, Fail};

use arrange::Stack;
use input::Input;
use serde_json::{json, Value};
use templates::Template;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct DiagramCore {
    d: Diagram,
}

#[wasm_bindgen]
impl DiagramCore {
    /// `seed`: where new ids start (`Date.now()` is fine).
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(seed: f64) -> DiagramCore {
        DiagramCore {
            d: Diagram::new(Input::gesture(seed)),
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> String {
        self.d.snapshot().to_string()
    }

    pub fn add_card(&mut self, spec: &str) -> String {
        Input::object(spec)
            .and_then(|o| self.d.add_card(&o))
            .answer()
            .to_string()
    }
    pub fn update_card(&mut self, id: &str, patch: &str) -> String {
        Input::object(patch)
            .and_then(|o| self.d.update_card(id, &o))
            .answer()
            .to_string()
    }
    pub fn connect(&mut self, spec: &str) -> String {
        Input::object(spec)
            .and_then(|o| self.d.connect(&o))
            .answer()
            .to_string()
    }
    pub fn update_arrow(&mut self, id: &str, patch: &str) -> String {
        Input::object(patch)
            .and_then(|o| self.d.update_arrow(id, &o))
            .answer()
            .to_string()
    }
    pub fn move_cards(&mut self, ids: &str, dx: f64, dy: f64, gesture: f64) -> String {
        Input::ids(ids)
            .and_then(|ids| self.d.move_cards(&ids, (dx, dy), Input::gesture(gesture)))
            .answer()
            .to_string()
    }
    pub fn resize(&mut self, id: &str, rect: &str, gesture: f64) -> String {
        Input::rect(rect)
            .and_then(|r| self.d.resize(id, r, Input::gesture(gesture)))
            .answer()
            .to_string()
    }
    /// `what`: `{nodes: [id], edges: [id]}`.
    pub fn delete(&mut self, what: &str) -> String {
        let read = Input::object(what).map(|o| {
            let list = |k: &str| -> Vec<String> {
                o.get(k).and_then(Value::as_array).map_or_default(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
            };
            (list("nodes"), list("edges"))
        });
        read.and_then(|(n, e)| self.d.delete(&n, &e))
            .answer()
            .to_string()
    }
    /// `how`: "front" or "back".
    pub fn stack(&mut self, ids: &str, how: &str) -> String {
        let how = Stack::parse(how).ok_or(Fail::NotReadable);
        how.and_then(|h| Input::ids(ids).and_then(|ids| self.d.stack(&ids, &h)))
            .answer()
            .to_string()
    }
    pub fn align(&mut self, ids: &str, how: &str) -> String {
        Input::ids(ids)
            .and_then(|ids| self.d.align(&ids, how))
            .answer()
            .to_string()
    }
    pub fn group(&mut self, ids: &str, label: &str) -> String {
        Input::ids(ids)
            .and_then(|ids| self.d.group(&ids, label))
            .answer()
            .to_string()
    }
    pub fn ungroup(&mut self, ids: &str) -> String {
        Input::ids(ids)
            .and_then(|ids| self.d.ungroup(&ids))
            .answer()
            .to_string()
    }
    #[must_use]
    pub fn copy(&self, ids: &str) -> String {
        Input::ids(ids)
            .and_then(|ids| self.d.copy(&ids))
            .answer()
            .to_string()
    }
    pub fn paste(&mut self, text: &str, x: f64, y: f64) -> String {
        self.d.paste(text, (x, y)).answer().to_string()
    }
    #[must_use]
    pub fn templates(&self) -> String {
        Value::Array(
            Template::all()
                .iter()
                .map(|t| json!({ "key": t.key() }))
                .collect(),
        )
        .to_string()
    }
    pub fn insert_template(&mut self, key: &str, lang: &str, x: f64, y: f64) -> String {
        self.d
            .insert_template(key, lang, (x, y))
            .answer()
            .to_string()
    }
    pub fn undo(&mut self) -> String {
        self.d.undo().answer().to_string()
    }
    pub fn redo(&mut self) -> String {
        self.d.redo().answer().to_string()
    }
    pub fn start_new(&mut self) {
        self.d.start_new();
    }
    pub fn rename(&mut self, name: &str) -> String {
        self.d.rename(name).answer().to_string()
    }
    /// `label`: the file's name, for a file that names no diagram.
    pub fn open(&mut self, text: &str, label: &str) -> String {
        self.d.open(text, label).answer().to_string()
    }
    #[must_use]
    pub fn export(&self) -> String {
        self.d.export().to_string()
    }
    pub fn take_last(&mut self) -> Option<String> {
        self.d.take_last()
    }
    #[must_use]
    pub fn peek(&self, text: &str) -> String {
        Diagram::peek(text).answer().to_string()
    }
    pub fn sync(&mut self, text: &str) -> String {
        self.d.sync(text).answer().to_string()
    }
}
