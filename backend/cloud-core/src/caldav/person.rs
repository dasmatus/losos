//! The signed-in person as a principal, and the lists above their
//! collections.

use super::{Kind, Properties, Rights};
use crate::util::Href;
use crate::xml::{Markup, Namespace, PropRequest, Response};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// Who asks.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(email), with(name, email), build)]
pub struct Person<'a> {
    login: &'a str,
    name: &'a str,
    email: &'a str,
}

impl Person<'_> {
    /// The address of a person's principal.
    #[must_use]
    pub fn address(login: &str) -> String {
        format!("/remote.php/dav/principals/users/{}/", Href::encode(login))
    }

    /// The principal.
    #[must_use]
    pub fn principal(&self) -> Properties {
        let address = Self::address(self.login);
        let me = Markup::href(&address);
        let mut addresses = String::new();
        if !self.email.is_empty() {
            addresses.push_str(&Markup::href(&format!("mailto:{}", self.email)));
        }
        addresses.push_str(&me);
        let name = if self.name.is_empty() {
            self.login
        } else {
            self.name
        };
        let home = |kind: Kind| Markup::href(&kind.home(self.login));
        Properties::new(address)
            .with(Namespace::Dav, "resourcetype", "<d:principal/>")
            .with(Namespace::Dav, "displayname", Markup::escape(name))
            .with(Namespace::Dav, "principal-URL", me.as_str())
            .with(Namespace::Dav, "current-user-principal", me.as_str())
            .with(Namespace::Dav, "group-membership", "")
            .with(Namespace::Caldav, "calendar-home-set", home(Kind::Calendar))
            .with(
                Namespace::Carddav,
                "addressbook-home-set",
                home(Kind::AddressBook),
            )
            .with(Namespace::Caldav, "calendar-user-address-set", addresses)
            .with(Namespace::Caldav, "calendar-user-type", "INDIVIDUAL")
            .with(
                Namespace::Sabre,
                "email-address",
                Markup::escape(self.email),
            )
    }

    /// A folder at `at` that only holds others.
    #[must_use]
    pub fn folder(&self, at: String, name: &str) -> Properties {
        let me = Markup::href(&Self::address(self.login));
        Properties::new(at)
            .with(Namespace::Dav, "resourcetype", "<d:collection/>")
            .with(Namespace::Dav, "displayname", Markup::escape(name))
            .with(Namespace::Dav, "current-user-principal", me.as_str())
            .with(Namespace::Dav, "owner", me)
            .with(
                Namespace::Dav,
                "current-user-privilege-set",
                Rights::Owner.privileges(),
            )
    }

    /// The top list `what` and, when `deep`, its one entry.
    #[must_use]
    pub fn top(&self, what: &str, request: &PropRequest, deep: bool) -> Vec<Response> {
        let at = format!("/remote.php/dav/{what}/");
        let mut out = vec![self.folder(at, what).answer(request)];
        if deep {
            let entry = match what {
                "principals" | "addressbooks" => {
                    self.folder(format!("/remote.php/dav/{what}/users/"), "users")
                }
                "principals/users" => self.principal(),
                "calendars" => self.folder(Kind::Calendar.home(self.login), self.login),
                _ => self.folder(Kind::AddressBook.home(self.login), self.login),
            };
            out.push(entry.answer(request));
        }
        out
    }
}
