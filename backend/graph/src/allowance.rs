//! What one request may have: how much it may ask for, and how much may
//! come back. The second is its own limit, since a short query inside a
//! long list is a large answer.

use std::sync::atomic::{AtomicUsize, Ordering};

use async_graphql::parser::types::ExecutableDocument;
use async_graphql::{Error, SelectionField, Variables};
use serde_json::Value;

use crate::price::Price;
use crate::size::Size;

/// The limits of one request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allowance {
    fields: usize,
    argued: usize,
    values: usize,
    introspection: bool,
}

/// How much, for whom.
enum Most {
    /// Fields in all, aliases and fragments included.
    Fields = 4000,
    /// Fields of a request that asks for the schema. The query every
    /// GraphQL tool sends stays under it.
    SchemaFields = 400,
    AnyonesFields = 200,
    /// Bytes of its arguments, a variable counted wherever it is named. The
    /// largest request holds a mail with its attachments.
    Argued = 64 << 20,
    AnyonesArgued = 256 << 10,
    /// Values in the answer: a library of 50,000 pictures fits.
    Values = 1_000_000,
    /// A public knowledge base of 10,000 notes, links and tags included.
    AnyonesValues = 300_000,
}

/// The values a request has left.
pub(crate) struct Budget(AtomicUsize);

impl Allowance {
    /// For a caller the service knows.
    #[must_use]
    pub fn known() -> Allowance {
        Allowance {
            fields: Most::Fields as usize,
            argued: Most::Argued as usize,
            values: Most::Values as usize,
            introspection: true,
        }
    }

    /// For anyone, signed in or not: enough for a page, and no schema.
    #[must_use]
    pub fn anyone() -> Allowance {
        Allowance {
            fields: Most::AnyonesFields as usize,
            argued: Most::AnyonesArgued as usize,
            values: Most::AnyonesValues as usize,
            introspection: false,
        }
    }

    pub(crate) fn budget(self) -> Budget {
        Budget(AtomicUsize::new(self.values))
    }

    /// Whether `document` stays within it.
    pub(crate) fn covers(self, document: &ExecutableDocument, variables: &Variables) -> bool {
        let size = Size::of(document, variables);
        if size.argued() > self.argued {
            return false;
        }
        if !size.introspects() {
            return size.fields() <= self.fields;
        }
        self.introspection && size.lists() <= 1 && size.fields() <= Most::SchemaFields as usize
    }
}

impl Budget {
    /// Takes what `body` adds to the answer out of it, all at once: a field
    /// too many is one refusal and not one for every item of a list.
    pub(crate) fn pay(&self, body: &Value, asked: SelectionField<'_>) -> Result<(), Error> {
        let price = Price::of(asked);
        self.0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |left| {
                price.pay(body, left)
            })
            .map(|_| ())
            .map_err(|_| Error::new("the answer is too large: ask for less at once"))
    }
}
