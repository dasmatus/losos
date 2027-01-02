//! Writing a change, once it is sure nobody made another one meanwhile.

use losos_repair_core::{Fault, Hands as _, Kind, Proposal, Service};
use serde_json::Value;

use super::OnBox;

impl OnBox {
    pub(super) fn change(&self, service: &Service, proposal: &Proposal) -> anyhow::Result<()> {
        self.ensure_same(service)?;
        let (before, after) = match service.kind() {
            Kind::App => self.app_change(service.id(), proposal)?,
            Kind::Store => self.store_change(service, proposal)?,
        };
        let (kind, id) = (service.kind(), service.id());
        self.try_out(kind, id, before, None, || self.write(kind, id, &after))
    }

    pub(super) fn ensure_same(&self, service: &Service) -> anyhow::Result<()> {
        let now = self.service(service.kind(), service.id());
        anyhow::ensure!(
            now.is_some_and(|now| now.mark() == service.mark()),
            "its settings changed in the meantime"
        );
        Ok(())
    }

    pub(super) fn saved(service: &Service, done: anyhow::Result<()>) -> Result<(), Fault> {
        done.map_err(|error| {
            tracing::warn!(id = %service.id(), ?error, "a repair could not be saved");
            Fault
        })
    }

    pub(super) fn write(&self, kind: Kind, id: &str, settings: &Value) -> anyhow::Result<()> {
        match kind {
            Kind::App => self.write_app(settings),
            Kind::Store => self.write_store(id, settings),
        }
    }
}
