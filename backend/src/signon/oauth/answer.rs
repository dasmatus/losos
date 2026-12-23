//! A person's answer to a device code on the approval page: which code
//! waits, and Allow or Deny, written to the journal like a sign-in.

use super::codes::UserCode;
use super::device_rows::Answer;
use super::Oauth;
use crate::signon::rules::Level;

/// A code waiting for a person, as the approval page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub client_name: String,
    pub user_code: String,
    pub scope: String,
}
impl Oauth {
    /// The code a person typed, if it still waits for an answer.
    #[must_use]
    pub fn waiting(&self, typed: &str, now: u64) -> Option<Waiting> {
        let code = UserCode::Letters.normalize(typed)?;
        let pending = self.grants.device_by_user_code(&code).ok().flatten()?;
        if pending.answer != Answer::Waiting || now >= pending.expires {
            return None;
        }
        Some(Waiting {
            client_name: self.client_name(&pending.client)?,
            user_code: code,
            scope: pending.scope,
        })
    }

    /// Record `name`'s answer, from a session at `level`, on the code they
    /// typed; false when the code no longer waits.
    #[must_use]
    pub fn decide(
        &self,
        typed: &str,
        (name, level): (&str, Level),
        approve: bool,
        now: u64,
    ) -> bool {
        let Some(code) = UserCode::Letters.normalize(typed) else {
            return false;
        };
        let answer = if approve {
            Answer::Approved
        } else {
            Answer::Denied
        };
        let kept = self
            .grants
            .answer(&code, answer, (name, level), now)
            .unwrap_or_else(|e| {
                tracing::error!(error = %e, "recording an answer to a device code");
                false
            });
        if kept {
            let event = if approve {
                "client-allowed"
            } else {
                "client-denied"
            };
            tracing::info!(target: "audit", event, name);
        }
        kept
    }
}
