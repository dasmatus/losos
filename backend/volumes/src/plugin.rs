//! Docker's volume plugin protocol: JSON over HTTP on a Unix socket, one
//! socket per account. Docker finds it as the volume driver `losos`.

use std::collections::BTreeMap;
use std::sync::Arc;

use anyhow::{ensure, Context as _};
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use losos_volumes_core::call::Call;
use losos_volumes_core::shown::Mounted;
use serde_json::{json, Value};

use crate::device::Account;
use crate::mounts::Mounts;
use crate::options::Options;
use crate::record::Record;
use crate::sealing::Key;

/// The plugin as one account's Docker sees it.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Plugin {
    account: Account,
    mounts: Arc<Mounts>,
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
        let given = Call::read(&body);
        // A task of its own: Docker hanging up must not stop a mount half way.
        let done = tokio::spawn(async move { plugin.act(&call, given).await }).await;
        Json(match done {
            Ok(Ok(answer)) => answer,
            Ok(Err(error)) => json!({ "Err": format!("{error:#}") }),
            Err(error) => json!({ "Err": error.to_string() }),
        })
    }

    async fn act(&self, call: &str, given: Call) -> anyhow::Result<Value> {
        let account = self.account.name();
        ensure!(self.mounts.admitted(account), "{account} is switched off");
        let name = given.name().as_str();
        match call {
            "Plugin.Activate" => {
                self.mounts.forget(self.account.name()).await;
                Ok(json!({ "Implements": ["VolumeDriver"] }))
            }
            "VolumeDriver.Capabilities" => Ok(json!({ "Capabilities": { "Scope": "global" } })),
            "VolumeDriver.Create" => {
                self.create(name, &given.opts().clone().unwrap_or_default())
                    .await?;
                Ok(json!({ "Err": "" }))
            }
            "VolumeDriver.Remove" => {
                self.remove(name).await?;
                Ok(json!({ "Err": "" }))
            }
            "VolumeDriver.Mount" => {
                let full = self.account.volume(name)?;
                let at = self.mounts.mount(&self.account, &full, given.id()).await?;
                Ok(json!({ "Mountpoint": at, "Err": "" }))
            }
            "VolumeDriver.Unmount" => {
                let full = self.account.volume(name)?;
                self.mounts.unmount(&full, given.id()).await?;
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
                let own = all.iter().filter_map(|one| self.account.own(one.name()));
                let volumes: Vec<Value> = own.map(|name| json!({ "Name": name })).collect();
                Ok(json!({ "Volumes": volumes, "Err": "" }))
            }
            _ => anyhow::bail!("no call {call}"),
        }
    }

    /// Make the volume. Docker asks on every box a task lands on, so one
    /// that is there already is fine, unless it was asked for differently.
    /// Without a recovery code no box could open a sealed one.
    async fn create(&self, name: &str, opts: &BTreeMap<String, String>) -> anyhow::Result<()> {
        let options = Options::parse(opts)?.with_sealed(self.account.seals());
        if self.account.seals() {
            Key::code(self.mounts.code())?;
        }
        let full = self.account.volume(name)?;
        let slot = self.mounts.slot(&full).await;
        let _still = slot.lock().await;
        let places = self.mounts.places().await?;
        places.ensure_volume(name, &full, &options).await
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
        let slot = self.mounts.slot(record.name()).await;
        let slot = slot.lock().await;
        let current = slot.as_ref().map(|active| active.writer().in_step());
        let here = current.as_ref().map(|current| {
            let at = self.mounts.path(record.name()).display().to_string();
            Mounted::new(at, current)
        });
        record.shown(name, here.as_ref())
    }
}
