//! The claims an edge signs about itself.

use super::{write_settings, Claim, ClaimError, Gateway, MAX_SETTINGS};
use crate::action::Action;
use losos_access::gateway::check::Settings;
use losos_access::gateway::passport::Owner;
use losos_access::gateway::{check, passport};
use std::path::Path;

impl Gateway {
    /// `POST /passport/settings`: take new settings signed by the owner and
    /// write them; the machine reboots to measure them.
    pub(crate) fn claim(&self, claim: &Claim, now: i64) -> std::result::Result<Owner, ClaimError> {
        if claim.settings.len() > MAX_SETTINGS {
            return Err(ClaimError::Malformed("too long".into()));
        }
        let settings: Settings = serde_json::from_str(&claim.settings)
            .map_err(|e| ClaimError::Malformed(e.to_string()))?;
        if settings.version() != 1 {
            return Err(ClaimError::Malformed(format!(
                "version {}",
                settings.version()
            )));
        }
        let p = settings.passport();
        let (statement, owner) = passport::verify(p.statement(), p.signature(), p.key(), now)
            .map_err(ClaimError::Passport)?;
        if *statement.edge_key() != self.public_hex {
            return Err(ClaimError::OtherEdgeKey(self.public_hex.clone()));
        }
        if settings.fees().losos_bps() != check::LOSOS_BPS
            || settings.fees().owner_bps() != check::OWNER_BPS
        {
            return Err(ClaimError::Fees);
        }
        settings.edge().validate().map_err(ClaimError::Edge)?;
        // The current owner signs a change; on a gateway with no owner yet,
        // the new passport's own key does.
        let signer = match std::fs::read_to_string(&self.opts.settings_file) {
            Ok(current) => serde_json::from_str::<Settings>(&current)
                .map_or_else(|_| p.key().clone(), |s| s.passport().key().clone()),
            Err(_) => p.key().clone(),
        };
        let (signer_key, _) =
            passport::check_owner_key(&signer, now).map_err(ClaimError::Passport)?;
        if !passport::signed_by(&signer_key, &claim.signature, claim.settings.as_bytes()) {
            return Err(ClaimError::NotTheOwner);
        }
        write_settings(Path::new(&self.opts.settings_file), &claim.settings)
            .map_err(ClaimError::Write)?;
        tracing::info!(
            target: Action::Passport.target(),
            "settings for {} accepted from {} ({}); rebooting to measure them",
            statement.url(), owner.user_id(), owner.fingerprint()
        );
        Ok(owner)
    }
}
