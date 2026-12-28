//! What a person makes of their own profile page: accolades they write
//! themselves, a few words of their own, and the order the page shows its
//! parts in.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// A part of the page. One a person left out of their list is hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Showcase {
    Accolades,
    Words,
    Forum,
    Repos,
}

/// Something they are proud of, serious or not, in their own words.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
#[serde(deny_unknown_fields)]
pub struct Accolade {
    /// One emoji, drawn as its medal.
    emblem: String,
    title: String,
    #[serde(default)]
    note: String,
}

/// The showcase that holds whatever they want to say.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit(body), new)]
#[serde(deny_unknown_fields)]
pub struct Words {
    #[serde(default)]
    title: String,
    #[serde(default)]
    body: String,
}

/// The page as it is kept and as every reader gets it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set)]
#[serde(default)]
pub struct Page {
    /// The order is theirs; the first three are on the small card.
    accolades: Vec<Accolade>,
    words: Words,
    showcases: Vec<Showcase>,
}

impl Default for Page {
    fn default() -> Page {
        Page {
            accolades: Vec::new(),
            words: Words::default(),
            showcases: vec![
                Showcase::Accolades,
                Showcase::Words,
                Showcase::Forum,
                Showcase::Repos,
            ],
        }
    }
}
