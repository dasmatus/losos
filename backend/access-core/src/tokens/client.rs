//! The OAuth clients whose tokens a box takes beside the ones made by hand.

/// The clients registered with LosOS Login in `modules/login-clients.nix`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Client {
    /// The LosOS companion (`losos agents install`).
    Companion,
    /// LosOS Desktop's backups. Its token reaches [`BackupsRoute`] and
    /// nothing else.
    Backups,
    /// The terminal (`losos login` on a box). Its token is the person who
    /// approved it, with that person's role, not a separate scope.
    Terminal,
}

impl Client {
    /// The `client_id` it is registered under.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Client::Companion => "losos-companion",
            Client::Backups => "losos-backups",
            Client::Terminal => "losos-tui",
        }
    }
}

/// The one route a backups token reaches: `POST`, which hands the computer
/// its LosOS Cloud app password and LosOS Repos token
/// (`backend/src/losos.rs`, `cmd_device_backups`).
pub struct BackupsRoute;

impl BackupsRoute {
    #[must_use]
    pub const fn path() -> &'static str {
        "/api/devices/backups"
    }

    /// May a backups token make this call? Only the one `POST`.
    #[must_use]
    pub fn allows(method: &str, path: &str) -> bool {
        method.eq_ignore_ascii_case("POST") && path == Self::path()
    }
}
