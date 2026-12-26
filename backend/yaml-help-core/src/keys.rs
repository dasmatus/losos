//! Every key of the web catalogue this language speaks by, so that a test
//! holds the catalogue to have them.

use alloc::{format, string::String, vec::Vec};

use crate::{kind::Kind, schema::Schema};

#[derive(Debug, Clone, Copy)]
pub enum Keys {}

impl Keys {
    #[must_use]
    pub fn all() -> Vec<String> {
        let kinds = Kind::known().into_iter();
        let mut keys: Vec<String> = kinds.flat_map(|kind| Schema::new(kind).keys()).collect();
        let flaws = [
            "key", "refused", "missing", "list", "single", "mapping", "choice", "number",
        ];
        let more = [
            "boolean",
            "reference",
            "expression",
            "function",
            "event",
            "header",
            "workflow",
        ];
        let flaws = flaws.into_iter().chain(more);
        keys.extend(flaws.map(|flaw| format!("yamlHelp.flaw.{flaw}")));
        keys.extend(["cloudInit.header", "unused", "refused"].map(|key| format!("yamlHelp.{key}")));
        keys.sort_unstable();
        keys.dedup();
        keys
    }
}
