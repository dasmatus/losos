//! Where under the person's DAV space a request points, and the addresses
//! of what is there.

use crate::util::Href;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// What a collection holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Calendar,
    AddressBook,
}

impl Kind {
    /// The address of `login`'s collections of this kind.
    #[must_use]
    pub fn home(self, login: &str) -> String {
        let login = Href::encode(login);
        match self {
            Kind::Calendar => format!("/remote.php/dav/calendars/{login}/"),
            Kind::AddressBook => format!("/remote.php/dav/addressbooks/users/{login}/"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// `/remote.php/dav/principals/`, `/calendars/`, `/addressbooks/`
    /// (and `/addressbooks/users/`): a list with one entry, the person's.
    Top(&'static str),
    Principal(String),
    Home(Kind, String),
    Collection(Kind, String, String),
    Object(Kind, String, String, String),
}

impl Place {
    /// `None`: not a calendar or contacts path; the files' `WebDAV` takes
    /// it. An error is a path among the calendars that names nothing.
    #[must_use]
    pub fn route(raw: &str) -> Option<Result<Place, ()>> {
        let path = Href::decode(raw)?;
        let rest = path.strip_prefix("/remote.php/dav/")?.trim_end_matches('/');
        let parts: Vec<&str> = rest.split('/').collect();
        let place = match parts.as_slice() {
            ["principals"] => Place::Top("principals"),
            ["principals", "users"] => Place::Top("principals/users"),
            ["principals", "users", login] => Place::Principal((*login).into()),
            ["calendars"] => Place::Top("calendars"),
            ["addressbooks"] => Place::Top("addressbooks"),
            ["addressbooks", "users"] => Place::Top("addressbooks/users"),
            ["calendars", below @ ..] => return Some(Self::below(Kind::Calendar, below)),
            ["addressbooks", "users", below @ ..] => {
                return Some(Self::below(Kind::AddressBook, below))
            }
            ["principals" | "addressbooks", ..] => return Some(Err(())),
            _ => return None,
        };
        Some(Ok(place))
    }

    fn below(kind: Kind, parts: &[&str]) -> Result<Place, ()> {
        match *parts {
            [login] => Ok(Place::Home(kind, login.into())),
            [login, uri] => Ok(Place::Collection(kind, login.into(), uri.into())),
            [login, uri, object] => {
                Ok(Place::Object(kind, login.into(), uri.into(), object.into()))
            }
            _ => Err(()),
        }
    }

    /// Whose part of the space this is; `None` is anyone's.
    #[must_use]
    pub fn owner(&self) -> Option<&str> {
        match self {
            Place::Top(_) => None,
            Place::Principal(owner)
            | Place::Home(_, owner)
            | Place::Collection(_, owner, _)
            | Place::Object(_, owner, _, _) => Some(owner),
        }
    }

    /// The collection this is, or is in: its kind, owner and name.
    #[must_use]
    pub fn collection(&self) -> Option<(Kind, &str, &str)> {
        match self {
            Place::Collection(kind, owner, uri) | Place::Object(kind, owner, uri, _) => {
                Some((*kind, owner, uri))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dav_addresses_route_to_the_right_place() {
        let route = |path: &str| Place::route(path).map(Result::ok);
        assert_eq!(
            route("/remote.php/dav/principals/users/eva/"),
            Some(Some(Place::Principal("eva".into())))
        );
        assert_eq!(
            route("/remote.php/dav/calendars/eva/personal/a%20b.ics"),
            Some(Some(Place::Object(
                Kind::Calendar,
                "eva".into(),
                "personal".into(),
                "a b.ics".into()
            )))
        );
        assert_eq!(
            route("/remote.php/dav/addressbooks/users/eva/contacts/"),
            Some(Some(Place::Collection(
                Kind::AddressBook,
                "eva".into(),
                "contacts".into()
            )))
        );
        assert_eq!(route("/remote.php/dav/files/eva/x"), None);
        assert_eq!(route("/remote.php/dav/calendars/eva/a/b/c"), Some(None));
        assert_eq!(route("/remote.php/dav/addressbooks/eva"), Some(None));
        assert_eq!(route("/remote.php/dav/principals/groups/a"), Some(None));
        assert_eq!(
            route("/remote.php/dav/calendars/"),
            Some(Some(Place::Top("calendars")))
        );
    }
}
