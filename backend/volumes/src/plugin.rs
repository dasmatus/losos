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
                let full = self.account.volume(name)?;
                let at = self.mounts.mount(&self.account, &full, &given.id).await?;
                Ok(json!({ "Mountpoint": at, "Err": "" }))
            }
            "VolumeDriver.Unmount" => {
                let full = self.account.volume(name)?;
                self.mounts.unmount(&full, &given.id).await?;
                Ok(json!({ "Err": "" }))
            }
            "VolumeDriver.Path" => {
                let at = self.mounts.path(&self.account.volume(name)?);
                Ok(json!({ "Mountpoint": at, "Err": "" }))
            }
            "VolumeDriver.Get" => {
                let full = self.account.volume(name)?;
                let (found, _) = self.mounts.places().await?.find(&full).await?;
                let volume = self.shown(name, &found.context("no such volume")?).await;
                Ok(json!({ "Volume": volume, "Err": "" }))
            }
            "VolumeDriver.List" => {
                let all = self.mounts.places().await?.list().await;
                let own = all.iter().filter_map(|one| self.account.own(&one.name));
                let volumes: Vec<Value> = own.map(|name| json!({ "Name": name })).collect();
                Ok(json!({ "Volumes": volumes, "Err": "" }))
            }
            _ => anyhow::bail!("no call {call}"),
        }
    }

    /// Make the volume. Docker asks on every box a task lands on, so one
    /// that is there already is fine, unless it was asked for differently.
    async fn create(&self, name: &str, opts: &HashMap<String, String>) -> anyhow::Result<()> {
        let options = Options::parse(opts)?;
        let full = self.account.volume(name)?;
        let slot = self.mounts.slot(&full).await;
        let _still = slot.lock().await;
        let places = self.mounts.places().await?;
        let (found, silent) = places.find(&full).await?;
        if let Some(there) = found {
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
        // Made before with as many copies, one would be on a box that did
        // answer. An empty volume must never stand in for that one.
        ensure!(
            silent.len() < options.copies.unwrap_or(1),
            "{name} may be on a box that does not answer: {}. Switch it on, unpair it, or ask \
             for more copies than there are such boxes",
            silent.join(", ")
        );
        let made = places.create(&full, options.new_blocks(), options.new_copies());
        let made = made.await?;
        tracing::info!("{full}: made, with copies on {}", made.boxes.join(", "));
        Ok(())
    }

    /// Delete the volume. Its place here is held to the end, so nothing
    /// mounts it while its copies go.
    async fn remove(&self, name: &str) -> anyhow::Result<()> {
        let full = self.account.volume(name)?;
        let slot = self.mounts.slot(&full).await;
        let still = slot.lock().await;
        ensure!(still.is_none(), "it is mounted");
        let places = self.mounts.places().await?;
        if let (Some(record), _) = places.find(&full).await? {
            places.remove(&record).await?;
            tracing::info!("{full}: deleted");
        }
        Ok(())
    }

    /// A volume as `docker volume inspect` shows it. Only the box that has
    /// it mounted knows which copies have every write.
    async fn shown(&self, name: &str, record: &Record) -> Value {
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
            let current = active.writer.in_step();
            let state = match current.len() {
                all if all == record.boxes.len() => "ready",
                some if some >= record.majority() => "degraded",
                _ => "stalled",
            };
            status["state"] = json!(state);
            status["current"] = json!(current);
            at = self.mounts.path(&record.name).display().to_string();
        }
        json!({ "Name": name, "Mountpoint": at, "Status": status })
    }
}
