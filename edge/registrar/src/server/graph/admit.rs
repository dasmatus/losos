//! Who may ask the edge's GraphQL anything: the boxes the old routes know,
//! and on an edge with open enrolment a box on its first contact.

use losos_edge_graph::Signed;

use super::super::{authenticate, lookup_tenant, token_fault, AppState};
use crate::error::ApiError;
use crate::relay;

impl AppState {
    /// The check of every authenticated route, before the query is read.
    pub(super) async fn admit(&self, signed: &Signed) -> Result<(), ApiError> {
        match authenticate(self, signed.appliance_id(), signed.token()).await {
            Ok(_) => Ok(()),
            Err(ApiError::Unauthorized) if self.may_enrol(signed).await? => Ok(()),
            Err(refused) => Err(refused),
        }
    }

    /// Whether `register` could enrol this box: nobody has its name yet, and
    /// its name and token are ones an enrolment takes. Its other fields are
    /// refused by their own routes, which do not know it.
    async fn may_enrol(&self, signed: &Signed) -> Result<bool, ApiError> {
        if self.enrolment.is_none()
            || !relay::dns_label(signed.appliance_id())
            || token_fault(signed.token().trim()).is_some()
        {
            return Ok(false);
        }
        let tenants = self.tenants.load(self.opts.tenants_file()).await?;
        let known = lookup_tenant(self, &tenants, signed.appliance_id()).await?;
        Ok(known.is_none())
    }

    /// As the guard notes it: boxes whose heartbeats were turned away are
    /// not pruned for their silence.
    pub(super) fn note_shed(&self) {
        tracing::warn!(target: crate::action::Action::Serve.target(), "shedding a GraphQL request");
        if let Ok(mut last) = self.last_shed.lock() {
            *last = Some(std::time::Instant::now());
        }
    }
}
