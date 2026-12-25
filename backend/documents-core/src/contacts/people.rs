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
}

impl Want {
    #[must_use]
    pub fn parse(said: &str) -> Want {
        match said {
            "email" => Want::Email,
            "matrix" => Want::Matrix,
            "mesh" => Want::Mesh,
            "box" => Want::Box,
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
        }
    }
}

/// One person a picker offers: a contact, or someone on this box.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(key, source, name, emails, matrix_id, contact_id),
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

/// Someone on this box: built by the HTTP layer from LosOS Login's people,
/// chat's server name, mail's domain and the profiles.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(get, set(matrix_id), with(name, display_name, email, matrix_id), build)]
pub struct Neighbour {
    name: String,
    display_name: String,
    email: Option<String>,
    /// Where chat runs on this box.
    matrix_id: Option<String>,
    picture: Option<String>,
}
