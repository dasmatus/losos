//! One object of a collection: an event, a task or a card.

use super::{Kind, Properties, Shelf};
use crate::util::Stamp;
use crate::xml::{Markup, Namespace, PropRequest, Response};
use alloc::format;
use alloc::string::{String, ToString};

/// A calendar object or card, as its row has it.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(data), build)]
pub struct Member<'a> {
    uri: &'a str,
    data: &'a str,
    etag: &'a str,
    component: Option<&'a str>,
    modified: i64,
}

impl Member<'_> {
    #[must_use]
    pub fn content_type(&self, kind: Kind) -> String {
        match (kind, self.component) {
            (Kind::Calendar, Some(component)) => format!(
                "text/calendar; charset=utf-8; component={}",
                component.to_ascii_lowercase()
            ),
            (Kind::Calendar, None) => "text/calendar; charset=utf-8".into(),
            (Kind::AddressBook, _) => "text/vcard; charset=utf-8".into(),
        }
    }

    /// The answer for the object, its text only when asked for by name.
    #[must_use]
    pub fn response(&self, within: &Shelf<'_>, request: &PropRequest) -> Response {
        Properties::new(within.object_href(self.uri))
            .with(Namespace::Dav, "getetag", Markup::escape(self.etag))
            .with(
                Namespace::Dav,
                "getcontenttype",
                self.content_type(within.into_kind()),
            )
            .with(
                Namespace::Dav,
                "getcontentlength",
                self.data.len().to_string(),
            )
            .with(
                Namespace::Dav,
                "getlastmodified",
                Stamp::new(self.modified).http(),
            )
            .with(Namespace::Dav, "resourcetype", "")
            .answer_with(request, |name| {
                let text = match within.kind() {
                    Kind::Calendar => (Some(Namespace::Caldav), "calendar-data"),
                    Kind::AddressBook => (Some(Namespace::Carddav), "address-data"),
                };
                (name.known() == text).then(|| Markup::escape(self.data))
            })
    }
}
