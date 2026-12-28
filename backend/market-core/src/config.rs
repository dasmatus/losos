//! Where the registrar is and who this box is to it.

use alloc::string::{String, ToString};

/// The registrar and this appliance's name and token there. A box with no
/// edge gateway configured has none.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Config {
    /// `https://register.<domain>`, no trailing slash.
    registrar_url: String,
    appliance_id: String,
    token_file: String,
}

impl Config {
    /// The configuration in lososd's environment, as `lookup` reads it.
    /// `None` when one of the three variables is unset or blank.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let get = |name: &str| lookup(name).filter(|value| !value.trim().is_empty());
        Self::from_parts(
            &get("LOSOS_REGISTRAR_URL")?,
            &get("LOSOS_APPLIANCE_ID")?,
            &get("LOSOS_PROXY_TOKEN_FILE")?,
        )
    }

    /// Only an `https://` registrar is accepted: the body carries the token.
    #[must_use]
    pub fn from_parts(url: &str, appliance_id: &str, token_file: &str) -> Option<Self> {
        let url = url.trim().trim_end_matches('/');
        if !url.starts_with("https://") || url.len() <= "https://".len() {
            return None;
        }
        Some(Self {
            registrar_url: url.to_string(),
            appliance_id: appliance_id.trim().to_string(),
            token_file: token_file.trim().to_string(),
        })
    }
}
