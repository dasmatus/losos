//! GIFs in LosOS Chat, from lososd's environment
//! (`modules/chat-gifs.nix`); the rules are `losos_chat_core::chat_gifs`.

pub use losos_chat_core::chat_gifs::{ChatGifs, Giphy, Rating};

/// lososd's environment, where the GIF settings are.
#[derive(Debug, Clone, Copy)]
pub struct Environment;

impl Environment {
    /// What it offers; a missing key means no GIPHY.
    #[must_use]
    pub fn gifs() -> ChatGifs {
        let read = |name: &str| std::env::var(name).unwrap_or_default();
        ChatGifs::from_values(
            &read("LOSOS_CHAT_GIPHY_KEY"),
            &read("LOSOS_CHAT_GIPHY_RATING"),
            &read("LOSOS_CHAT_TENOR"),
        )
    }
}
