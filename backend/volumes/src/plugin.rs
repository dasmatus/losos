//! Docker's volume plugin protocol: JSON over HTTP on a Unix socket, one
//! socket per account. Docker finds it as the volume driver `losos`.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{ensure, Context as _};
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::device::Account;
use crate::mounts::Mounts;
use crate::options::Options;
use crate::record::Record;

/// The plugin as one account's Docker sees it.
pub struct Plugin {
    pub account: Account,
    pub mounts: Arc<Mounts>,
}

/// What Docker sends; every call fills in what it needs.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
struct Call {
    name: String,
    opts: Option<HashMap<String, String>>,
    #[serde(rename = "ID")]
    id: String,
}

impl Plugin {
    pub fn router(self) -> Router {
        Router::new()
            .route("/{call}", post(Self::answer))
            .with_state(Arc::new(self))
    }

    /// One call. Docker reads a failure from `Err`, not from the status.
    async fn answer(
        State(plugin): State<Arc<Self>>,
        Path(call): Path<String>,
        body: Bytes,
    ) -> Json<Value> {
        // Docker sends some calls with no body, or with `null`.
        let given = serde_json::from_slice::<Option<Call>>(&body);
        let given = given.ok().flatten().unwrap_or_default();
        // A task of its own: Docker hanging up must not stop a mount half way.
        let done = tokio::spawn(async move { plugin.act(&call, given).await }).await;
        Json(match done {
            Ok(Ok(answer)) => answer,
            Ok(Err(error)) => json!({ "Err": format!("{error:#}") }),
            Err(error) => json!({ "Err": error.to_string() }),
        })
    }

    async fn act(&self, call: &str, given: Call) -> anyhow::Result<Value> {
        let name = given.name.as_str();
        match call {
            "Plugin.Activate" => {
                self.mounts.forget(&self.account.name).await;
                Ok(json!({ "Implements": ["VolumeDriver"] }))
            }
            "VolumeDriver.Capabilities" => Ok(json!({ "Capabilities": { "Scope": "global" } })),
            "VolumeDriver.Create" => {
                self.create(name, &given.opts.unwrap_or_default()).await?;
                Ok(json!({ "Err": "" }))
            }
            "VolumeDriver.Remove" => {
                self.remove(name).await?;
                Ok(json!({ "Err": "" }))
            }
            "VolumeDriver.Mount" => {
                let at = self.mounts.mount(&self.account, name, &given.id).await?;
                Ok(json!({ "Mountpoint": at, "Err": "" }))
            }
            "VolumeDriver.Unmount" => {
                self.mounts.unmount(name, &given.id).await?;
                Ok(json!({ "Err": "" }))
            }
            "VolumeDriver.Path" => Ok(json!({ "Mountpoint": self.mounts.path(name), "Err": "" })),
            "VolumeDriver.Get" => {
                let found = self.mounts.places().await?.find(name).await?;
                let volume = self.shown(&found.context("no such volume")?).await;
                Ok(json!({ "Volume": volume, "Err": "" }))
            }
            "VolumeDriver.List" => {
                let mut volumes = Vec::new();
                for record in self.mounts.places().await?.list().await {
                    volumes.push(json!({ "Name": record.name }));
                }
                Ok(json!({ "Volumes": volumes, "Err": "" }))
            }
            _ => anyhow::bail!("no call {call}"),
        }
    }

    /// Make the volume. Docker asks on every box a task lands on, so one
    /// that is there already is fine, unless it was asked for differently.
    async fn create(&self, name: &str, opts: &HashMap<String, String>) -> anyhow::Result<()> {
        let options = Options::parse(opts)?;
        let places = self.mounts.places().await?;
        if let Some(there) = places.find(name).await? {
            ensure!(
                options.blocks.is_none_or(|blocks| blocks == there.blocks),
                "{name} exists with another size"
            );
            ensure!(
                options
                    .copies
                    .is_none_or(|copies| copies == there.boxes.len()),
                "{name} exists with {} copies",
                there.boxes.len()
            );
            return Ok(());
        }
        let made = places.create(name, options.new_blocks(), options.new_copies());
        let made = made.await?;
        tracing::info!("{name}: made, with copies on {}", made.boxes.join(", "));
        Ok(())
    }

    async fn remove(&self, name: &str) -> anyhow::Result<()> {
        let slot = self.mounts.slot(name).await;
        ensure!(slot.lock().await.is_none(), "it is mounted");
        let places = self.mounts.places().await?;
        if let Some(record) = places.find(name).await? {
            places.remove(&record).await?;
            tracing::info!("{name}: deleted");
        }
        Ok(())
    }

    /// A volume as `docker volume inspect` shows it. Only the box that has
    /// it mounted knows which copies have every write.
    async fn shown(&self, record: &Record) -> Value {
        let slot = self.mounts.slot(&record.name).await;
        let slot = slot.lock().await;
        let mut status = json!({
            "size": record.bytes(),
            "copies": record.boxes.len(),
            "boxes": record.boxes,
            "state": "ready",
        });
        let mut at = String::new();
        if let Some(active) = slot.as_ref() {
            let current = active.writer.in_step().await;
            let state = match current.len() {
                all if all == record.boxes.len() => "ready",
                some if some >= record.majority() => "degraded",
                _ => "stalled",
            };
            status["state"] = json!(state);
            status["current"] = json!(current);
            at = self.mounts.path(&record.name).display().to_string();
        }
        json!({ "Name": record.name, "Mountpoint": at, "Status": status })
    }
}
