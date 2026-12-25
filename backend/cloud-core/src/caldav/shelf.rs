//! One collection: its addresses, its sync token and its properties.

use super::{BodyLimit, Kind, Person, Properties, Rights};
use crate::util::Href;
use crate::xml::{Element, Markup, Namespace};
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write;

/// A calendar or address book, as its row has it.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(kind), take(kind), build)]
pub struct Shelf<'a> {
    kind: Kind,
    owner: &'a str,
    uri: &'a str,
    name: &'a str,
    description: &'a str,
    color: Option<&'a str>,
    /// Calendars: which components it takes, `VEVENT,VTODO`.
    components: &'a str,
    timezone: Option<&'a str>,
    position: i64,
    /// The current sync token's number.
    sync: i64,
}

impl Shelf<'_> {
    #[must_use]
    pub fn href(&self) -> String {
        format!("{}{}/", self.kind.home(self.owner), Href::encode(self.uri))
    }

    #[must_use]
    pub fn object_href(&self, uri: &str) -> String {
        format!("{}{}", self.href(), Href::encode(uri))
    }

    pub(super) const fn sync_prefix() -> &'static str {
        "http://sabre.io/ns/sync/"
    }

    #[must_use]
    pub fn sync_token(&self) -> String {
        format!("{}{}", Self::sync_prefix(), self.sync)
    }

    /// The collection's properties, for the person signed in as `login`.
    #[must_use]
    pub fn properties(&self, login: &str, rights: Rights) -> Properties {
        let token = Markup::escape(&self.sync_token());
        let all = Properties::new(self.href())
            .with(Namespace::Dav, "displayname", Markup::escape(self.name))
            .with(Namespace::Cs, "getctag", token.as_str())
            .with(Namespace::Dav, "sync-token", token)
            .with(
                Namespace::Dav,
                "owner",
                Markup::href(&Person::address(self.owner)),
            )
            .with(
                Namespace::Oc,
                "owner-principal",
                Markup::escape(&format!("principals/users/{}", self.owner)),
            )
            .with(
                Namespace::Dav,
                "current-user-principal",
                Markup::href(&Person::address(login)),
            )
            .with(
                Namespace::Dav,
                "current-user-privilege-set",
                rights.privileges(),
            )
            .with(
                Namespace::Dav,
                "supported-report-set",
                Rights::reports(self.kind),
            );
        match self.kind {
            Kind::Calendar => self.calendar(all),
            Kind::AddressBook => self.address_book(all),
        }
    }

    fn calendar(&self, all: Properties) -> Properties {
        let mut all = all
            .with(
                Namespace::Dav,
                "resourcetype",
                "<d:collection/><cal:calendar/>",
            )
            .with(
                Namespace::Caldav,
                "calendar-description",
                Markup::escape(self.description),
            );
        if let Some(color) = self.color {
            all = all.with(Namespace::Apple, "calendar-color", Markup::escape(color));
        }
        let components = self
            .components
            .split(',')
            .filter(|component| !component.trim().is_empty())
            .fold(String::new(), |mut out, component| {
                let name = Markup::escape(component.trim());
                let _ = write!(out, "<cal:comp name=\"{name}\"/>");
                out
            });
        all = all
            .with(
                Namespace::Apple,
                "calendar-order",
                self.position.to_string(),
            )
            .with(
                Namespace::Caldav,
                "supported-calendar-component-set",
                components,
            )
            .with(
                Namespace::Caldav,
                "supported-calendar-data",
                "<cal:calendar-data content-type=\"text/calendar\" version=\"2.0\"/>",
            );
        if let Some(zone) = self.timezone {
            all = all.with(Namespace::Caldav, "calendar-timezone", Markup::escape(zone));
        }
        all.with(
            Namespace::Caldav,
            "max-resource-size",
            BodyLimit::Object.bytes().to_string(),
        )
    }

    fn address_book(&self, all: Properties) -> Properties {
        all.with(
            Namespace::Dav,
            "resourcetype",
            "<d:collection/><card:addressbook/>",
        )
        .with(
            Namespace::Carddav,
            "addressbook-description",
            Markup::escape(self.description),
        )
        .with(
            Namespace::Carddav,
            "supported-address-data",
            "<card:address-data-type content-type=\"text/vcard\" version=\"3.0\"/><card:address-data-type content-type=\"text/vcard\" version=\"4.0\"/>",
        )
        .with(
            Namespace::Carddav,
            "max-resource-size",
            BodyLimit::Object.bytes().to_string(),
        )
    }

    /// The object names an `<d:href>` list points at, inside the
    /// collection: each address as written, and the name when it is one.
    #[must_use]
    pub fn named_in(&self, root: &Element) -> Vec<(String, Option<String>)> {
        let base = Href::decode(&self.href()).unwrap_or_default();
        root.children_named(Namespace::Dav.uri(), "href")
            .map(|href| {
                let raw = href.deep_text();
                let path = match raw.split_once("://") {
                    Some((_, rest)) => rest.find('/').map_or("", |slash| &rest[slash..]),
                    None => raw.as_str(),
                };
                let uri = Href::decode(path)
                    .unwrap_or_default()
                    .strip_prefix(&base)
                    .filter(|uri| !uri.is_empty() && !uri.contains('/'))
                    .map(ToOwned::to_owned);
                (raw, uri)
            })
            .collect()
    }
}
