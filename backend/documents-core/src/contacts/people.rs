//! What a picker asks for and what it is offered.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// Which people a picker wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want {
    Any,
    Email,
    Matrix,
    Mesh,
    /// The people on this box alone, every one of them, contact or not:
    /// the book's "On this box" view.
    Box,
    /// Whom a repository can be shared with: everyone on this box and on the
    /// boxes paired with it, by their account in LosOS Repos.
    Repos,
}

impl Want {
    #[must_use]
    pub fn parse(said: &str) -> Want {
        match said {
            "email" => Want::Email,
            "matrix" => Want::Matrix,
            "mesh" => Want::Mesh,
            "box" => Want::Box,
            "repos" => Want::Repos,
            _ => Want::Any,
        }
    }

    /// The word [`Want::parse`] reads back.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Want::Any => "any",
            Want::Email => "email",
            Want::Matrix => "matrix",
            Want::Mesh => "mesh",
            Want::Box => "box",
            Want::Repos => "repos",
        }
    }

    /// Whether it leaves the address books out.
    #[must_use]
    pub fn skips_the_book(self) -> bool {
        matches!(self, Want::Box | Want::Repos)
    }
}

/// One person a picker offers: a contact, or someone on this box or on a
/// box paired with it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(key, source, name, emails, matrix_id, contact_id, account, box_name),
    take(name),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    key: String,
    source: String,
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    picture: Option<String>,
    #[serde(default)]
    emails: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    matrix_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mesh_address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    contact_id: Option<String>,
    /// Their account in this box's LosOS Repos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    account: Option<String>,
    /// The box they are on, when it is another one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    box_name: Option<String>,
}

/// The book's matches for a picker, ranked, with every Matrix ID in the
/// book so the caller can leave out box people already there.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, edit, take(matches), new)]
#[serde(rename_all = "camelCase")]
pub struct Matches {
    matches: Vec<Ranked>,
    known_matrix_ids: Vec<String>,
}

/// A match and how good it is ([`super::Folded::rank`]).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(suggestion), new)]
pub struct Ranked {
    rank: u8,
    #[serde(flatten)]
    suggestion: Suggestion,
}

/// Someone on this box, built by the HTTP layer from LosOS Login's people,
/// chat's server name, mail's domain and the profiles, or someone on a box
/// paired with it ([`super::Roster`]).
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(
    get,
    set(matrix_id),
    with(name, display_name, email, matrix_id, account),
    build
)]
pub struct Neighbour {
    name: String,
    display_name: String,
    email: Option<String>,
    /// Where chat runs on this box.
    matrix_id: Option<String>,
    picture: Option<String>,
    /// Their account in this box's LosOS Repos.
    account: Option<String>,
    /// The other box they are on.
    box_name: Option<String>,
}
