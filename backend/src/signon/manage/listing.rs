//! What the account pane lists: the app's date, each passkey with its id,
//! and until when changes are open.

use super::super::passkey::wire::Base64Url;
use super::super::service::Service;
use super::super::token::Token;
use super::gate::Gate;
use serde::Serialize;

/// One passkey as listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyListing {
    pub id: String,
    pub label: String,
    pub created: u64,
    pub used: Option<u64>,
}

/// A person's factors, without any secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    /// When the app was added, if it was.
    pub app: Option<u64>,
    pub passkeys: Vec<KeyListing>,
    /// Whether this box can keep an app (it was given a key to seal with).
    pub app_available: bool,
    /// Until when changes are open, if they are.
    pub elevated_until: Option<u64>,
}

impl Service {
    /// The factors of the person behind `token`.
    ///
    /// # Errors
    /// As [`Service::signed`], or [`Gate::Unavailable`] when the store fails.
    pub fn listing(&self, token: Option<&Token>, now: u64) -> Result<Listing, Gate> {
        let (token, person) = self.signed(token, now)?;
        let (app, keys) = self
            .store
            .rows(|rows| Ok((rows.app(&person.name)?, rows.passkeys(&person.name)?)))
            .map_err(|_| Gate::Unavailable)?;
        Ok(Listing {
            app: app.map(|row| row.created),
            passkeys: keys
                .into_iter()
                .map(|key| KeyListing {
                    id: Base64Url::encode(&key.id),
                    label: key.label,
                    created: key.created,
                    used: key.used,
                })
                .collect(),
            app_available: self.seal.is_some(),
            elevated_until: self.pending.elevated_until(&token.digest(), now),
        })
    }
}
