//! How the box runs chat, from the environment `modules/chat.nix` sets.

use std::path::PathBuf;

use super::Settings;

/// How the box runs chat, and the files that go with it.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get, build)]
pub struct Config {
    settings: Settings,
    /// The application service token, read at each use.
    as_token_file: PathBuf,
    /// Where the devices LosOS Chat's pages hold are kept, so they keep
    /// needing a LosOS Login session across restarts. `None` keeps them in
    /// memory only.
    page_devices: Option<PathBuf>,
}

impl Config {
    pub fn from_env() -> Option<Config> {
        let homeserver = std::env::var("LOSOS_CHAT_HOMESERVER").ok()?;
        let homeserver = homeserver.trim();
        if !Settings::is_loopback(homeserver) {
            tracing::warn!(%homeserver, "LOSOS_CHAT_HOMESERVER is not on loopback; chat is off");
            return None;
        }
        let server_name = std::env::var("LOSOS_CHAT_SERVER_NAME").ok()?;
        let as_token_file = PathBuf::from(std::env::var_os("LOSOS_CHAT_AS_TOKEN_FILE")?);
        let login = std::env::var("LOSOS_CHAT_LOGIN").ok();
        let federation = std::env::var("LOSOS_CHAT_FEDERATION").ok();
        Some(Config {
            settings: Settings::from_values(homeserver, &server_name, login, federation.as_deref()),
            as_token_file,
            page_devices: std::env::var_os("LOSOS_CHAT_PAGE_DEVICES").map(PathBuf::from),
        })
    }
}
