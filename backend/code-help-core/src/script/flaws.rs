//! What works in a script, but likely not as meant: a member, a reading, a
//! file or a prop that does not exist.

use alloc::{string::ToString, vec, vec::Vec};

use losos_editor_core::Flaw;

use super::ScriptHelp;
use crate::kind::Kind;
use crate::token::{Shape, Token, Zone};

impl ScriptHelp<'_> {
    pub(crate) fn flaws(&self) -> Vec<Flaw> {
        let tokens = self.script.reader().tokens().iter().enumerate();
        let found = tokens.filter_map(|(index, token)| {
            self.script.begin();
            let (key, more) = match token.shape() {
                Shape::Word if token.zone() == Zone::Tag => self.wrong_prop(index, token)?,
                Shape::Word => self.wrong_member(index, token)?,
                Shape::Text { closed: true } => self.wrong_text(index, token)?,
                _ => return None,
            };
            let name = token.inside().to_string();
            let name = if token.is_text() {
                name
            } else {
                token.text().to_string()
            };
            let mut holes = vec![("name", name)];
            holes.extend(more);
            let range = self.within.range(&(token.from()..token.to()));
            Some(Flaw::warning(range, key, holes))
        });
        found.collect()
    }

    fn wrong_member(&self, index: usize, token: &Token<'_>) -> Option<Wrong> {
        let dot = index.checked_sub(1)?;
        if !self.script.is_at('.', dot) {
            return None;
        }
        let kind = self.script.before(dot);
        let Kind::Named(name) = &kind else {
            return None;
        };
        // An entry has whatever fields the app gave it.
        if name == "Entry" || !self.script.api().lists(name) {
            return None;
        }
        let known = self.script.api().member(&kind, token.text()).is_some();
        (!known).then(|| ("codeHelp.flaw.member", Vec::new()))
    }

    fn wrong_text(&self, index: usize, token: &Token<'_>) -> Option<Wrong> {
        let text = token.inside();
        // A text put together from parts is not known here.
        if token.text().starts_with(['`', '}']) {
            return None;
        }
        let kind = self.script.text_wants(index);
        if kind == Kind::Named("File".to_string()) {
            let known = self.files.is_empty() || self.files.iter().any(|file| file == text);
            return (!known).then(|| ("codeHelp.flaw.file", Vec::new()));
        }
        let choices = self.script.api().choices(&kind)?;
        if choices.iter().any(|choice| choice == text) {
            return None;
        }
        let reading = kind == Kind::Named("Reading".to_string());
        let key = if reading {
            "codeHelp.flaw.reading"
        } else {
            "codeHelp.flaw.choice"
        };
        Some((key, vec![("choices", choices.join(", "))]))
    }

    fn wrong_prop(&self, index: usize, token: &Token<'_>) -> Option<Wrong> {
        let before = index.checked_sub(1)?;
        if self.script.is_at('<', before) || self.script.is_at('/', before) {
            return None;
        }
        let of = self.script.tag_name(index)?;
        let props = self.script.api().props(&of)?;
        let name = token.text();
        let known =
            matches!(name, "key" | "children") || props.iter().any(|prop| prop.name() == name);
        (!known).then(|| ("codeHelp.flaw.prop", vec![("of", of)]))
    }
}

/// The key of a sentence, and what goes into it beside the name.
type Wrong = (&'static str, Vec<(&'static str, alloc::string::String)>);
