//! Where in the answer an error belongs. async-graphql's dynamic schema
//! drops a resolver's `path`, and a request with several refused fields
//! would not say which refusal is whose.

use std::sync::Arc;

use async_graphql::{Context, Error, PathSegment, Response, ServerError};

/// How much a response says went wrong.
enum Limit {
    /// Errors in one response. Every place where fragments overlap may be
    /// one, and that is far more than the fields a request may ask for.
    Errors = 100,
}

/// The path of a field, carried on its error until the response is whole.
pub(crate) struct Place(Vec<PathSegment>);

impl Place {
    /// The field being resolved in `context`.
    pub(crate) fn of(context: &Context<'_>) -> Place {
        let bare = ServerError::new("", None);
        Place(context.set_error_path(bare).path)
    }

    /// `error`, as this field's.
    pub(crate) fn mark(self, mut error: Error) -> Error {
        error.source = Some(Arc::new(self));
        error
    }

    /// Keeps the first errors, and gives every marked one its path.
    pub(crate) fn settle(mut response: Response) -> Response {
        response.errors.truncate(Limit::Errors as usize);
        for error in &mut response.errors {
            let marked = error.source::<Place>().map(|place| place.0.clone());
            error.path = marked.unwrap_or_else(|| std::mem::take(&mut error.path));
        }
        response
    }
}
