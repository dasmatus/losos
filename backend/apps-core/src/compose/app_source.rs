//! A Compose file and the files beside it, as they are written and kept.

use super::{content_hash::ContentHash, AppFolder, Project, Stack};
use crate::apps::{Refusal, ShapeCtx};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use serde_json::{json, Map, Value};

/// What someone wrote to run something on the box.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct AppSource {
    /// The Compose file as written, YAML or JSON.
    compose: String,
    /// The files beside it, by path relative to it.
    files: Vec<(String, String)>,
}

impl AppSource {
    /// A name for exactly this text and these files. A save that names the
    /// one it started from never undoes somebody else's change.
    #[must_use]
    pub fn revision(&self) -> String {
        let mut files: Vec<_> = self.files.iter().collect();
        files.sort();
        let whole = json!([self.compose, files]).to_string();
        ContentHash::of(whole.as_bytes()).short().to_string()
    }

    /// Give each file that is empty the text `text_of` has for its path.
    #[must_use]
    pub fn filled(mut self, text_of: impl Fn(&str) -> Option<String>) -> Self {
        for (path, text) in self.files.iter_mut().filter(|(_, text)| text.is_empty()) {
            *text = text_of(path).unwrap_or_default();
        }
        self
    }

    /// Hold it to the box's rules, the ones its start applies, and say which
    /// port its page is on. `doc` is what its Compose file says.
    ///
    /// # Errors
    /// The first thing in it the box refuses, in a sentence.
    pub fn check(&self, doc: Value, ctx: &ShapeCtx) -> Result<Option<u16>, Refusal> {
        let names: Vec<String> = self.files.iter().map(|(path, _)| path.clone()).collect();
        let project = Project::shape(doc, ctx, &names)?;
        Stack::build(&project, ctx, Some(self))?;
        Ok(project.primary())
    }

    /// What the page is sent: the text and its files, as it sends them back.
    #[must_use]
    pub fn view(&self) -> Value {
        let files: Map<String, Value> = self
            .files
            .iter()
            .map(|(path, text)| (path.clone(), json!(text)))
            .collect();
        json!({ "compose": self.compose, "files": files })
    }
}

impl AppFolder for AppSource {
    type Error = &'static str;

    fn read(&self, path: &str) -> Result<Vec<u8>, Self::Error> {
        self.files
            .iter()
            .find(|(name, _)| name == path)
            .map(|(_, text)| text.as_bytes().to_vec())
            .ok_or("no such file")
    }

    fn walk(&self) -> Result<Vec<String>, Self::Error> {
        let mut all: Vec<String> = self.files.iter().map(|(path, _)| path.clone()).collect();
        all.sort();
        Ok(all)
    }

    /// Only text is sent, and it is kept without the right to run it.
    fn runs(&self, _path: &str) -> Result<bool, Self::Error> {
        Ok(false)
    }
}

#[cfg(test)]
mod tests;
