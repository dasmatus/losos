//! The fields of a collection a client may set.

use super::Kind;
use crate::xml::{Element, Name, Namespace};
use alloc::string::String;
use alloc::vec::Vec;

/// Fields for a new or changed collection; a field left out stays.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set(description, color), take(description))]
pub struct Fields {
    name: Option<String>,
    description: Option<String>,
    color: Option<String>,
    components: Option<String>,
    timezone: Option<String>,
    position: Option<i64>,
}

impl Fields {
    /// The fields in a `<d:prop>`, and the properties no client may set.
    #[must_use]
    pub fn read(prop: &Element) -> (Fields, Vec<Name>) {
        let mut fields = Fields::default();
        let mut refused = Vec::new();
        for element in prop.children() {
            let text = element.deep_text();
            match element.name().known() {
                (Some(Namespace::Dav), "displayname") => fields.name = Some(text),
                (Some(Namespace::Caldav), "calendar-description")
                | (Some(Namespace::Carddav), "addressbook-description") => {
                    fields.description = Some(text);
                }
                (Some(Namespace::Apple), "calendar-color") => fields.color = Some(text),
                (Some(Namespace::Apple), "calendar-order") => fields.position = text.parse().ok(),
                (Some(Namespace::Caldav), "calendar-timezone") => fields.timezone = Some(text),
                (Some(Namespace::Caldav), "supported-calendar-component-set") => {
                    let components: Vec<String> = element
                        .children_named(Namespace::Caldav.uri(), "comp")
                        .filter_map(|component| component.attr("name"))
                        .map(str::to_ascii_uppercase)
                        .collect();
                    if !components.is_empty() {
                        fields.components = Some(components.join(","));
                    }
                }
                (Some(Namespace::Dav), "resourcetype") => {}
                _ => refused.push(element.name().clone()),
            }
        }
        (fields, refused)
    }

    /// The fields of a new collection, from an MKCOL's or MKCALENDAR's
    /// body.
    ///
    /// # Errors
    /// When the body asks for another kind than the address is for.
    pub fn of_new(kind: Kind, root: Option<&Element>) -> Result<Fields, &'static str> {
        let dav = Namespace::Dav.uri();
        let mut fields = Fields::default();
        if let Some(prop) = root.and_then(|root| root.find(&[(dav, "set"), (dav, "prop")])) {
            if let Some(asked) = prop.child(dav, "resourcetype") {
                let (space, local) = match kind {
                    Kind::Calendar => (Namespace::Caldav, "calendar"),
                    Kind::AddressBook => (Namespace::Carddav, "addressbook"),
                };
                if asked.child(space.uri(), local).is_none() {
                    return Err("only calendars here, or only address books");
                }
            }
            fields = Self::read(prop).0;
        }
        if kind == Kind::AddressBook {
            fields.components = None;
        }
        Ok(fields)
    }
}
