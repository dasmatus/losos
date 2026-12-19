//! GIFs in LosOS Chat: what `GET /api/chat` tells the page about GIPHY
//! and Tenor (`modules/chat-gifs.nix` sets the environment). lososd never
//! talks to either: GIPHY's API terms want the browser to search and load
//! every picture itself, and Tenor is only its embed page in a frame.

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
    pub key: String,
    pub rating: Rating,
}

/// What the chat page may offer: GIPHY search, Tenor embeds, both or none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatGifs {
    pub giphy: Option<Giphy>,
    pub tenor: bool,
}

impl ChatGifs {
    /// From lososd's environment; a missing key means no GIPHY.
    #[must_use]
    pub fn from_env() -> Self {
        Self::from_values(
            &std::env::var("LOSOS_CHAT_GIPHY_KEY").unwrap_or_default(),
            &std::env::var("LOSOS_CHAT_GIPHY_RATING").unwrap_or_default(),
            &std::env::var("LOSOS_CHAT_TENOR").unwrap_or_default(),
        )
    }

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
mod tests {
    use super::{ChatGifs, Rating};
    use serde_json::json;

    #[test]
    fn nothing_set_offers_nothing() {
        let gifs = ChatGifs::from_values("", "", "");
        assert_eq!(gifs.giphy, None);
        assert!(!gifs.tenor);
    }

    #[test]
    fn a_key_with_a_rating_is_giphy() {
        let gifs = ChatGifs::from_values(" abcDEF123 ", "pg-13", "1");
        let giphy = gifs.giphy.clone().expect("giphy");
        assert_eq!(giphy.key, "abcDEF123");
        assert_eq!(giphy.rating, Rating::ParentsCautioned);
        assert!(gifs.tenor);
    }

    #[test]
    fn a_key_that_is_not_one_is_dropped() {
        assert_eq!(
            ChatGifs::from_values("abc\" onload=x", "g", "0").giphy,
            None
        );
    }

    #[test]
    fn an_unknown_rating_is_the_mildest() {
        assert_eq!(Rating::parse("nc-17"), Rating::General);
    }

    #[test]
    fn the_view_carries_them() {
        let view = ChatGifs::from_values("k1", "r", "0").joined_to(json!({ "available": true }));
        assert_eq!(
            view,
            json!({
                "available": true,
                "gifs": { "giphy": { "key": "k1", "rating": "r" }, "tenor": false },
            })
        );
    }
}
