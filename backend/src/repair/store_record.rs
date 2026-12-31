//! A Store service's settings: the values of its record, shown to the rules
//! as a Compose file with one service.

use anyhow::Context as _;
use losos_repair_core::{Kind, Proposal, Service};
use serde_json::{json, Map, Value};

use super::OnBox;
use crate::losos::Losos;
use crate::store::{StoreInstalled, StoreKind};

impl OnBox {
    fn installed(&self, id: &str) -> anyhow::Result<Option<StoreInstalled>> {
        let store = self.backend().serialized(Losos::load_store)?;
        let found = store.installed().iter().find(|one| one.id() == id);
        Ok(found
            .filter(|one| one.kind() == StoreKind::Service)
            .cloned())
    }

    /// The service with this id, or nothing when there is none, or a person
    /// wrote its Compose file.
    pub(super) fn store_service(&self, id: &str) -> anyhow::Result<Option<Service>> {
        let Some(record) = self.installed(id)? else {
            return Ok(None);
        };
        let row = serde_json::to_value(&record)?;
        if !row["compose"].is_null() {
            return Ok(None);
        }
        let deploy = std::fs::read(self.deploy_file(id)).unwrap_or_default();
        let deploy: Value = serde_json::from_slice(&deploy).unwrap_or_default();
        let service = Service::build()
            .kind(Kind::Store)
            .id(id.to_string())
            .name(record.name().clone())
            .reason(deploy["message"].as_str().unwrap_or_default().to_string())
            .compose(Self::as_compose(&row))
            .mark(Self::mark(&row["values"].to_string()));
        Ok(Some(service.done()))
    }

    /// Values that say how the box runs the service, not its settings.
    fn is_own(name: &str) -> bool {
        matches!(name, "transport" | "command" | "port" | "frontPort")
    }

    pub(super) fn as_compose(row: &Value) -> Value {
        let values = row["values"].as_object().cloned().unwrap_or_default();
        let settings = values.iter().filter(|(name, _)| !Self::is_own(name));
        let environment: Map<String, Value> = settings
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        let command = values.get("command").unwrap_or(&row["command"]);
        json!({
            "services": { "service": {
                "image": row["package"].as_str().or_else(|| row["installRef"].as_str()),
                "environment": environment,
                "command": command,
            } },
            "x-losos": { "port": values.get("port") },
        })
    }

    /// The service's values as they are, and as `proposal` has them.
    pub(super) fn store_change(
        &self,
        service: &Service,
        proposal: &Proposal,
    ) -> anyhow::Result<(Value, Value)> {
        let record = self
            .installed(service.id())?
            .context("the service is gone")?;
        let before = record.values().clone().unwrap_or_else(|| json!({}));
        let after = Self::as_values(&before, &proposal.over(service.compose()))?;
        Ok((before, after))
    }

    /// The values that say what `compose` does. The Store's units take
    /// short lines without quotes (`modules/store/record.jq`).
    pub(super) fn as_values(before: &Value, compose: &Value) -> anyhow::Result<Value> {
        let shown = &compose["services"]["service"];
        let mut after = shown["environment"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        let fits = after.values().all(|value| {
            value
                .as_str()
                .is_none_or(|text| !text.contains(['"', '\\', '\n', '\r', '\t']))
        });
        anyhow::ensure!(fits, "a value the Store cannot take");
        let kept = before.as_object().into_iter().flatten();
        after.extend(
            kept.filter(|(name, _)| Self::is_own(name))
                .map(|(name, value)| (name.clone(), value.clone())),
        );
        if !shown["command"].is_null() {
            after.insert("command".into(), shown["command"].clone());
        }
        if !compose["x-losos"]["port"].is_null() {
            after.insert("port".into(), compose["x-losos"]["port"].clone());
        }
        Ok(Value::Object(after))
    }

    /// The Store's worker starts it again when its record changes. What the
    /// last start said goes first, so that nobody takes it for the new one's.
    pub(super) fn write_store(&self, id: &str, values: &Value) -> anyhow::Result<()> {
        let _ = std::fs::remove_file(self.deploy_file(id));
        self.backend().serialized(|losos| {
            let mut store = losos.load_store()?;
            let mut found = store.installed_mut().iter_mut();
            let record = found
                .find(|one| one.id() == id)
                .context("the service is gone")?;
            record.set_values(Some(values.clone()));
            let record = record.clone();
            losos.save_store(&store)?;
            losos.save_installed(&record)
        })
    }
}
