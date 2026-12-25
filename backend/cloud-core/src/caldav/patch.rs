//! A PROPPATCH of a collection: what it sets and clears, and its answer.

use super::Fields;
use crate::xml::{Element, Name, Namespace, PropChange, Response};
use alloc::string::String;
use alloc::vec::Vec;

/// The changes of one PROPPATCH.
#[derive(Debug, losos_fields::Fields)]
#[fields(get(fields), edit(fields))]
pub struct Patch {
    fields: Fields,
    set: Vec<Name>,
    removed: Vec<Name>,
    refused: Vec<Name>,
}

impl Patch {
    #[must_use]
    pub fn new(changes: Vec<PropChange>) -> Patch {
        let mut prop = Element::new(Namespace::Dav.name("prop"));
        let mut removed = Vec::new();
        for change in changes {
            match change {
                PropChange::Set(element) => prop.children_mut().push(element),
                PropChange::Remove(name) => removed.push(name),
            }
        }
        let (mut fields, refused) = Fields::read(&prop);
        for name in &removed {
            match name.known() {
                (Some(Namespace::Apple), "calendar-color") => fields.set_color(Some(String::new())),
                (Some(Namespace::Caldav), "calendar-description")
                | (Some(Namespace::Carddav), "addressbook-description") => {
                    fields.set_description(Some(String::new()));
                }
                _ => {}
            }
        }
        Patch {
            fields,
            set: prop.names(),
            removed,
            refused,
        }
    }

    /// The answer when a property may not be set. All or nothing (RFC 4918
    /// 9.2): nothing is set then.
    #[must_use]
    pub fn refusal(&self, href: String) -> Option<Response> {
        if self.refused.is_empty() {
            return None;
        }
        let mut response = Response::new(href);
        for name in &self.set {
            let status = if self.refused.contains(name) {
                "403 Forbidden"
            } else {
                "424 Failed Dependency"
            };
            response.other_mut().push((name.clone(), status));
        }
        Some(response)
    }

    /// The answer once every change is made.
    #[must_use]
    pub fn done(self, href: String) -> Response {
        let mut response = Response::new(href);
        response.set_found(
            self.set
                .into_iter()
                .chain(self.removed)
                .map(|name| (name, String::new()))
                .collect(),
        );
        response
    }
}
