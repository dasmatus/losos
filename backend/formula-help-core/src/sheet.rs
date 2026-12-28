//! A formula in a cell of LosOS Sheets.

use alloc::{string::String, vec::Vec};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Place};

mod call;
mod column;
mod flaws;
mod function;
mod offers;
mod order;
mod table;
mod token;

pub(crate) use function::Function;
pub use table::Table;
use token::{Shape, Token};

/// A formula and the sheet it reads.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(new)]
pub struct Sheet {
    text: String,
    table: Table,
}

impl Sheet {
    /// Where the formula itself starts: after its `=`.
    fn start(&self) -> usize {
        let blank = self.text.len() - self.text.trim_start().len();
        blank + usize::from(self.text[blank..].starts_with('='))
    }

    fn tokens(&self) -> Vec<Token<'_>> {
        Token::all(&self.text, self.start())
    }

    /// The name a byte is in or at the end of, by its place in the tokens.
    fn name_at(tokens: &[Token<'_>], at: usize) -> Option<usize> {
        let touches = |token: &Token<'_>| {
            token.shape() == Shape::Name && token.from() <= at && at <= token.to()
        };
        tokens.iter().position(touches)
    }
}

impl Language for Sheet {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "text"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        self.offered(self.place().byte(at))
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        let tokens = self.tokens();
        let index = Sheet::name_at(&tokens, self.place().byte(at))?;
        let token = tokens[index];
        let range = self.place().range(token.from(), token.to());
        let calls = tokens
            .get(index + 1)
            .is_some_and(|next| next.shape() == Shape::Open);
        if calls {
            let function = Function::named(token.text())?;
            return Some(Hover::new(range, function.shape(), Some(function.about())));
        }
        let (name, row) = Table::split(token.text());
        let column = self.table.named(name)?;
        let about = if row.is_some() { "cell" } else { "column" };
        let about = Some(alloc::format!("formulaHelp.sheet.{about}"));
        Some(Hover::new(range, column.shape(token.text(), name), about))
    }

    fn call(&self, at: usize) -> Option<Call> {
        self.called(self.place().byte(at))
    }

    fn flaws(&self) -> Vec<Flaw> {
        self.found()
    }
}
