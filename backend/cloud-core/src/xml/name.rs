//! The namespaces the cloud speaks, and names in them.

use alloc::borrow::ToOwned;
use alloc::string::String;

/// A namespace with a prefix of its own in the answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Namespace {
    Dav,
    Oc,
    Nc,
    Sabre,
    Caldav,
    Carddav,
    Cs,
    Apple,
}

impl Namespace {
    #[must_use]
    pub const fn uri(self) -> &'static str {
        match self {
            Namespace::Dav => "DAV:",
            Namespace::Oc => "http://owncloud.org/ns",
            Namespace::Nc => "http://losos.cloud/ns",
            Namespace::Sabre => "http://sabredav.org/ns",
            Namespace::Caldav => "urn:ietf:params:xml:ns:caldav",
            Namespace::Carddav => "urn:ietf:params:xml:ns:carddav",
            Namespace::Cs => "http://calendarserver.org/ns/",
            Namespace::Apple => "http://apple.com/ns/ical/",
        }
    }

    /// The prefix the answers use, declared once on the root.
    #[must_use]
    pub const fn prefix(self) -> &'static str {
        match self {
            Namespace::Dav => "d",
            Namespace::Oc => "oc",
            Namespace::Nc => "nc",
            Namespace::Sabre => "s",
            Namespace::Caldav => "cal",
            Namespace::Carddav => "card",
            Namespace::Cs => "cs",
            Namespace::Apple => "x1",
        }
    }

    const fn all() -> [Namespace; 8] {
        [
            Namespace::Dav,
            Namespace::Oc,
            Namespace::Nc,
            Namespace::Sabre,
            Namespace::Caldav,
            Namespace::Carddav,
            Namespace::Cs,
            Namespace::Apple,
        ]
    }

    /// The namespace with this address, when it is one of ours.
    #[must_use]
    pub fn of(uri: &str) -> Option<Namespace> {
        Self::all().into_iter().find(|space| space.uri() == uri)
    }

    /// Every prefix, as the attributes of an answer's root.
    #[must_use]
    pub const fn declarations() -> &'static str {
        r#"xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns" xmlns:nc="http://losos.cloud/ns" xmlns:s="http://sabredav.org/ns" xmlns:cal="urn:ietf:params:xml:ns:caldav" xmlns:card="urn:ietf:params:xml:ns:carddav" xmlns:cs="http://calendarserver.org/ns/" xmlns:x1="http://apple.com/ns/ical/""#
    }

    #[must_use]
    pub fn name(self, local: &str) -> Name {
        Name::new(self.uri(), local)
    }
}

/// A namespaced name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name {
    pub ns: String,
    pub local: String,
}

impl Name {
    #[must_use]
    pub fn new(ns: &str, local: &str) -> Name {
        Name {
            ns: ns.to_owned(),
            local: local.to_owned(),
        }
    }

    #[must_use]
    pub fn is(&self, ns: &str, local: &str) -> bool {
        self.ns == ns && self.local == local
    }

    /// The name to match on: its namespace, when it is ours, and its own.
    #[must_use]
    pub fn known(&self) -> (Option<Namespace>, &str) {
        (Namespace::of(&self.ns), &self.local)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_namespace_is_declared_and_found_by_its_address() {
        for space in Namespace::all() {
            assert_eq!(Namespace::of(space.uri()), Some(space));
            let declared = std::format!(r#"xmlns:{}="{}""#, space.prefix(), space.uri());
            assert!(Namespace::declarations().contains(&declared));
        }
        assert_eq!(Namespace::of("urn:x"), None);
    }
}
