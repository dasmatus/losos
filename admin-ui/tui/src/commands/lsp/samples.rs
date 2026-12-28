//! The languages of the code blocks in a Markdown file: those of widgets
//! and mini-apps, and password rules.

use losos_code_help_core::{BoxCode, Samples};
use losos_editor_core::Language;

use super::languages::Languages;

pub(super) struct Code;

impl Samples for Code {
    fn names(&self) -> Vec<&'static str> {
        let mut names = BoxCode.names();
        names.push("rhai");
        names
    }

    fn read(&self, name: &str, code: String) -> Option<Box<dyn Language>> {
        if name == "rhai" {
            return Some(Languages::rules(code));
        }
        BoxCode.read(name, code)
    }
}
