//! rust-analyzer's library with a door for JavaScript. A page puts a
//! repository's files in, opens it, and asks for the parameter names of one
//! file at a time. Nothing here reads a disk, a network or a clock.
#![forbid(unsafe_code)]

mod crates;
mod hints;

use crates::Graph;
use hir::ChangeWithProcMacros;
use hints::Names;
use ide::{AnalysisHost, FileId, SourceRoot};
use ide_db::base_db::{FileSet, VfsPath};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(text: &str);
}

/// One repository at one commit.
#[wasm_bindgen]
pub struct Repository {
    /// The files that are not opened yet, by path from the top. Rust's own
    /// library is under `/std/`.
    texts: BTreeMap<String, String>,
    numbers: BTreeMap<String, FileId>,
    host: AnalysisHost,
}

#[wasm_bindgen]
impl Repository {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Repository {
        std::panic::set_hook(Box::new(|panic| error(&panic.to_string())));
        Repository {
            texts: BTreeMap::new(),
            numbers: BTreeMap::new(),
            host: AnalysisHost::default(),
        }
    }

    pub fn put(&mut self, path: String, text: String) {
        self.texts.insert(path, text);
    }

    /// Hands every file to rust-analyzer, with the crates they are part of.
    pub fn open(&mut self) {
        let texts = std::mem::take(&mut self.texts);
        let mut change = ChangeWithProcMacros::default();
        let (mut own, mut library) = (FileSet::default(), FileSet::default());
        for (number, path) in (0..).zip(texts.keys()) {
            let file = FileId::from_raw(number);
            let set = if path.starts_with("/std/") { &mut library } else { &mut own };
            let whole = if path.starts_with('/') { path.clone() } else { format!("/code/{path}") };
            set.insert(file, VfsPath::new_virtual_path(whole));
            self.numbers.insert(path.clone(), file);
        }
        change.set_roots(vec![SourceRoot::new_local(own), SourceRoot::new_library(library)]);
        change.set_crate_graph(Graph::of(&texts, &self.numbers));
        for (path, text) in texts {
            change.change_file(self.numbers[&path], Some(text));
        }
        self.host.apply_change(change);
    }

    /// The names in the file at `path`, as JSON: `[[line, column, "name:"]]`,
    /// the line from 1 and the column in UTF-16 units from 0.
    pub fn hints(&self, path: &str) -> String {
        let names = self.numbers.get(path);
        let names = names.map(|file| Names::of(&self.host.analysis(), *file));
        serde_json::Value::from(names.unwrap_or_default()).to_string()
    }
}
