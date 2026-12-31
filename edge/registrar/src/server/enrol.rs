//! Boxes nobody listed: how a gateway takes one in when it first hears of it.

use super::{lookup_tenant, names, token_fault, AppState};
use crate::action::Action;
use crate::error::ApiError;
use crate::relay;

impl AppState {
    /// Open enrolment (`losos.edgeGateway.lan.openEnrolment`): make the tenant
    /// `id`, which nobody listed, with the token it presented, checked like a
    /// whitelist row. A known id falls through to the ordinary check, so a
    /// second box that claims it is simply unauthorized.
    pub(super) async fn enrol_on_first_contact(
        &self,
        id: &str,
        hostname: &str,
        token: &str,
    ) -> Result<(), ApiError> {
        let Some(enrolment) = &self.enrolment else {
            return Ok(());
        };
        let tenants = self.tenants.load(self.opts.tenants_file()).await?;
        if lookup_tenant(self, &tenants, id).await?.is_some() {
            return Ok(());
        }
        let token = token.trim();
        if !relay::dns_label(id) || !relay::dns_name(hostname) {
            tracing::warn!(
                target: Action::Enrol.target(),
                "refusing to enrol {:?} as {:?}: not a DNS label and a DNS name",
                id,
                hostname,
            );
            return Err(ApiError::Unauthorized);
        }
        if let Some(fault) = token_fault(token) {
            tracing::warn!(
                target: Action::Enrol.target(),
                "refusing to enrol {:?}: its token is {fault}",
                id,
            );
            return Err(ApiError::Unauthorized);
        }
        if let Some(holder) = names::holder_besides(self, id, hostname).await? {
            tracing::warn!(
                target: Action::Enrol.target(),
                "refusing to enrol {:?} as {:?}: {holder} holds that name",
                id,
                hostname,
            );
            return Err(crate::error::RegistryError::HostnameTaken {
                hostname: hostname.to_string(),
                holder,
            }
            .into());
        }
        enrolment.enrol(id, hostname, token).await?;
        Ok(())
    }
}
