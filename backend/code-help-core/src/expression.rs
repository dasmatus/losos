//! One expression of a widget made from a reading: arithmetic over `m`, the
//! reading, with `stat.` and `fmt.` (`admin-ui/app/src/widgets/expr.ts`,
//! which also finds what does not parse).

use alloc::{string::String, vec::Vec};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Place};

use crate::answer::Within;
use crate::script::ScriptHelp;

/// An expression, the reading it is about, and where it is written for each
/// item of a list, the expression that gives the list.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(new)]
pub struct Expression {
    text: String,
    reading: String,
    items: Option<String>,
}

impl Expression {
    fn help(&self) -> ScriptHelp<'_> {
        let list = self.items.as_deref();
        ScriptHelp::expression(
            &self.text,
            Within::new(self.place(), 0),
            &self.reading,
            list,
        )
    }
}

impl Language for Expression {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "javascript"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        self.help().offers(self.place().byte(at))
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        self.help().hover(self.place().byte(at))
    }

    fn call(&self, at: usize) -> Option<Call> {
        self.help().call(self.place().byte(at))
    }

    fn flaws(&self) -> Vec<Flaw> {
        self.help().unknown()
    }
}
