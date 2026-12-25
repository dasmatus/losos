//! Who a hostname belongs to on this edge.
//!
//! Traefik routes a name to one box. A box that could take a name another
//! box holds would get its traffic, and with TLS passthrough a router ahead
//! of the rightful one. A name belongs to the operator's whitelist row that
//! lists it, to the enrolled box that registered it first, and to whichever
//! tenant the registry holds under it now; nobody else may take it.

use super::{AppState, TenantEntry};
use crate::error::ApiError;
use crate::registry::{holder_of, HostnameOf};

impl HostnameOf for TenantEntry {
    fn hostname_of(&self) -> &str {
        &self.hostname
    }
}

/// The id other than `id` that holds `hostname` on this edge, if any.
pub(super) async fn holder_besides(
    st: &AppState,
    id: &str,
    hostname: &str,
) -> Result<Option<String>, ApiError> {
    let listed = st.tenants.load(st.opts.tenants_file()).await?;
    if let Some(holder) = holder_of(&listed, hostname, id) {
        return Ok(Some(holder));
    }
    if let Some(enrolment) = &st.enrolment {
        let enrolled = st
            .enrolled
            .load_optional(&enrolment.tenants_file().to_string_lossy())
            .await?;
        if let Some(holder) = holder_of(&enrolled, hostname, id) {
            return Ok(Some(holder));
        }
    }
    Ok(st.reg.holder(hostname, id).await)
}
