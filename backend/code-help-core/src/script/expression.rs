//! Help in an expression, where every name and every member is known.

use alloc::{string::ToString, vec, vec::Vec};

use losos_editor_core::{Flaw, Offer};

use super::ScriptHelp;
use crate::answer::Within;
use crate::api::{Api, Frame};
use crate::kind::Kind;
use crate::reader::{Dialect, Reader};
use crate::token::{Shape, Token};
use crate::value::Script;

impl<'a> ScriptHelp<'a> {
    /// `items` is the expression a list comes from, for one written for
    /// each `it` of the list.
    pub(crate) fn expression(
        text: &'a str,
        within: Within<'a>,
        reading: &str,
        items: Option<&str>,
    ) -> ScriptHelp<'a> {
        let reading = Kind::Named(reading.to_string());
        let api = || Api::new(Frame::Expression).with("m", &reading);
        let api = match items {
            None => api(),
            Some(items) => {
                let script = Script::new(Reader::new(items, Dialect::Script), api());
                script.begin();
                let item = match script.value(0, usize::MAX, 0).0 {
                    Kind::List(item) => *item,
                    _ => Kind::Any,
                };
                api().with("it", &item)
            }
        };
        ScriptHelp {
            script: Script::new(Reader::new(text, Dialect::Script), api),
            within,
            files: &[],
        }
    }

    /// The only words that are no names.
    pub(super) fn literals() -> Vec<Offer> {
        let mut words = Self::keywords(false);
        words.retain(|word| matches!(word.name().as_str(), "true" | "false" | "null"));
        words
    }

    /// Names and members there are none of, and texts nothing equals.
    pub(crate) fn unknown(&self) -> Vec<Flaw> {
        let mut flaws = self.flaws();
        let tokens = self.script.reader().tokens().iter().enumerate();
        let words = tokens.filter(|(_, token)| token.shape() == Shape::Word);
        for (index, token) in words {
            let range = self.within.range(&(token.from()..token.to()));
            let told = flaws.iter().any(|flaw| *flaw.range() == range);
            if let Some(key) = self.unknown_word(index, token).filter(|_| !told) {
                let holes = vec![("name", token.text().to_string())];
                flaws.push(Flaw::warning(range, key, holes));
            }
        }
        flaws
    }

    fn unknown_word(&self, index: usize, token: &Token<'_>) -> Option<&'static str> {
        self.script.begin();
        let api = self.script.api();
        if index > 0 && self.script.is_at('.', index - 1) {
            let kind = self.script.before(index - 1);
            let known = kind == Kind::Any || api.member(&kind, token.text()).is_some();
            return (!known).then_some("codeHelp.flaw.member");
        }
        let given = api.globals();
        let known = matches!(token.text(), "true" | "false" | "null")
            || given.iter().any(|one| one.name() == token.text());
        (!known).then_some("codeHelp.flaw.name")
    }
}
