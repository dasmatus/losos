//! Who a call to the mail server is made as.

use alloc::{
    format,
    string::{String, ToString},
};

/// The administrators of the mail servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admin {
    /// `STALWART_RECOVERY_ADMIN` in `modules/mail.nix`. It manages the
    /// server's registry and acts as each person.
    Master,
    /// The fallback administrator of a Stalwart 0.15 store, which the
    /// upgrade's copy (`losos-mail migrate`) reads accounts with.
    Legacy,
}

impl Admin {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Admin::Master => "losos",
            Admin::Legacy => "losos-admin",
        }
    }

    /// The login that acts as `address` with the recovery administrator's
    /// secret: Stalwart 1.0's impersonation, `<account>%<admin>`. The
    /// account is a whole address.
    #[must_use]
    pub fn as_person(address: &str) -> String {
        format!("{address}%{}", Admin::Master.name())
    }
}

/// Basic credentials for the mail server.
#[derive(Clone, PartialEq, losos_fields::Fields)]
#[fields(get)]
pub struct Login {
    user: String,
    secret: String,
}

impl Login {
    /// `user:secret`, as Basic credentials and Stalwart's own setting for
    /// its recovery administrator write it.
    #[must_use]
    pub fn pair(&self) -> String {
        format!("{}:{}", self.user, self.secret)
    }

    /// The administrator itself.
    #[must_use]
    pub fn admin(secret: String) -> Login {
        Login {
            user: Admin::Master.name().to_string(),
            secret,
        }
    }

    /// The person named `name` in `domain`, impersonated with the
    /// administrator's secret.
    #[must_use]
    pub fn person(name: &str, domain: &str, secret: String) -> Login {
        Login {
            user: Admin::as_person(&format!("{name}@{domain}")),
            secret,
        }
    }
}
