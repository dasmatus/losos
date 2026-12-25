//! Which report a REPORT asks for, and the properties it wants back.

use super::Shelf;
use crate::xml::{Element, Markup, Namespace, PropRequest, Response};
use alloc::format;
use alloc::string::String;
use alloc::vec;

/// A report the box answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Report {
    /// The objects at a list of addresses.
    Multiget,
    /// The objects a calendar's filter takes.
    CalendarQuery,
    /// Every card.
    AddressBookQuery,
    /// What changed since a sync token.
    Sync,
}

/// How far a client's copy is, by the sync token it sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Since {
    /// No token: everything.
    Start,
    Change(i64),
    /// Not a token the box gives out.
    Unknown,
}

impl Report {
    #[must_use]
    pub fn of(root: &Element) -> Option<Report> {
        match root.name().known() {
            (Some(Namespace::Caldav), "calendar-multiget")
            | (Some(Namespace::Carddav), "addressbook-multiget") => Some(Report::Multiget),
            (Some(Namespace::Caldav), "calendar-query") => Some(Report::CalendarQuery),
            (Some(Namespace::Carddav), "addressbook-query") => Some(Report::AddressBookQuery),
            (Some(Namespace::Dav), "sync-collection") => Some(Report::Sync),
            _ => None,
        }
    }

    /// The properties a report wants of each object; their `ETag`s when it
    /// does not say.
    #[must_use]
    pub fn properties(root: &Element) -> PropRequest {
        let dav = Namespace::Dav.uri();
        if root.child(dav, "allprop").is_some() {
            return PropRequest::everything();
        }
        PropRequest::Props(
            root.child(dav, "prop")
                .map_or_else(|| vec![Namespace::Dav.name("getetag")], Element::names),
        )
    }

    /// A multistatus, with the sync token to ask from next time.
    #[must_use]
    pub fn document(responses: &[Response], token: Option<&str>) -> String {
        let mut body = Response::multistatus(responses);
        if let Some(token) = token {
            let end = body.rfind("</d:multistatus>").unwrap_or(body.len());
            body.insert_str(
                end,
                &format!("<d:sync-token>{}</d:sync-token>", Markup::escape(token)),
            );
        }
        body
    }
}

impl Since {
    /// The token in a sync-collection's root.
    #[must_use]
    pub fn read(root: &Element) -> Since {
        let token = root
            .child(Namespace::Dav.uri(), "sync-token")
            .map_or_default(Element::deep_text);
        if token.is_empty() {
            return Since::Start;
        }
        token
            .strip_prefix(Shelf::sync_prefix())
            .and_then(|number| number.parse().ok())
            .map_or(Since::Unknown, Since::Change)
    }
}
