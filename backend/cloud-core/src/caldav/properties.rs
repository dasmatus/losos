//! The properties of one resource, and the answer they make.

use crate::xml::{Name, Namespace, PropRequest, Response};
use alloc::string::String;
use alloc::vec::Vec;

/// What a resource at an address has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Properties {
    at: String,
    all: Vec<(Name, String)>,
}

impl Properties {
    #[must_use]
    pub fn new(at: String) -> Properties {
        Properties {
            at,
            all: Vec::new(),
        }
    }

    /// The same resource with one more property.
    #[must_use]
    pub fn with(mut self, space: Namespace, local: &str, value: impl Into<String>) -> Properties {
        self.all.push((space.name(local), value.into()));
        self
    }

    /// The answer for the resource: what it has, picked by what was asked.
    #[must_use]
    pub fn answer(self, request: &PropRequest) -> Response {
        self.answer_with(request, |_| None)
    }

    /// The same, where `lazy` supplies the costly properties (the object's
    /// text) only when they are asked for by name.
    #[must_use]
    pub fn answer_with(
        self,
        request: &PropRequest,
        lazy: impl Fn(&Name) -> Option<String>,
    ) -> Response {
        let mut response = Response::new(self.at);
        match request {
            PropRequest::PropName => {
                response.set_found(
                    self.all
                        .into_iter()
                        .map(|(name, _)| (name, String::new()))
                        .collect(),
                );
            }
            PropRequest::AllProp(include) => {
                response.set_found(self.all);
                for name in include {
                    if let Some(value) = lazy(name) {
                        response.found_mut().push((name.clone(), value));
                    }
                }
            }
            PropRequest::Props(names) => {
                for name in names {
                    let value = self
                        .all
                        .iter()
                        .find(|(known, _)| known == name)
                        .map(|(_, value)| value.clone())
                        .or_else(|| lazy(name));
                    response.put(name.clone(), value);
                }
            }
        }
        response
    }
}
