//! GIFs in LosOS Chat: what `GET /api/chat` tells the page about GIPHY
//! and Tenor, from the values `modules/chat-gifs.nix` sets. lososd never
//! talks to either: GIPHY's API terms want the browser to search and load
//! every picture itself, and Tenor is only its embed page in a frame.

use alloc::borrow::ToOwned;
use alloc::string::String;

use serde::Serialize;
use serde_json::Value;

/// The strongest GIPHY rating a search may show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Rating {
    #[serde(rename = "g")]
    General,
    #[serde(rename = "pg")]
    ParentalGuidance,
    #[serde(rename = "pg-13")]
    ParentsCautioned,
    #[serde(rename = "r")]
    Restricted,
}

impl Rating {
    /// GIPHY's name for a rating; anything unknown is the mildest.
    #[must_use]
    pub fn parse(name: &str) -> Self {
        match name.trim() {
            "pg" => Rating::ParentalGuidance,
            "pg-13" => Rating::ParentsCautioned,
            "r" => Rating::Restricted,
            _ => Rating::General,
        }
    }
}

/// GIPHY's half: the key the page searches with, and the rating cap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Giphy {
    key: String,
    rating: Rating,
}

/// What the chat page may offer: GIPHY search, Tenor embeds, both or none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatGifs {
    giphy: Option<Giphy>,
    tenor: bool,
}

impl ChatGifs {
    /// From the three values as `modules/chat-gifs.nix` writes them.
    #[must_use]
    pub fn from_values(key: &str, rating: &str, tenor: &str) -> Self {
        let key = key.trim();
        // A key is letters and digits; anything else would be a typo
        // the page would only send to GIPHY to be refused.
        let usable = !key.is_empty() && key.chars().all(|letter| letter.is_ascii_alphanumeric());
        ChatGifs {
            giphy: usable.then(|| Giphy {
                key: key.to_owned(),
                rating: Rating::parse(rating),
            }),
            tenor: tenor.trim() == "1",
        }
    }

    /// The chat view with these under `gifs`.
    #[must_use]
    pub fn joined_to(self, mut view: Value) -> Value {
        if let Value::Object(fields) = &mut view {
            fields.insert(
                "gifs".to_owned(),
                serde_json::to_value(self).unwrap_or(Value::Null),
            );
        }
        view
    }
}

#[cfg(test)]
mod tests;
