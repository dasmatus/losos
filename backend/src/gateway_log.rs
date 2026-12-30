//! What the local gateway changed here, in `gateway-log.json` beside the
//! state. The entries and how many are kept are `losos-edge-core`'s.

use std::path::{Path, PathBuf};

use actix_web::HttpRequest;
use serde_json::{json, Value};

use crate::edge::{Change, Changes, GatewayAdmin, What};
use crate::io_backend::{atomic_write, IoLosos};
use crate::losos::Losos;

/// The log and its file.
pub(crate) struct GatewayLog;

impl GatewayLog {
    fn file(backend: &IoLosos) -> PathBuf {
        backend
            .paths()
            .state_file()
            .with_file_name("gateway-log.json")
    }

    /// Which of the gateway's admins a relayed call is from.
    pub(crate) fn admin(req: &HttpRequest) -> Option<GatewayAdmin> {
        let named = req.headers().get("x-losos-edge-by")?.to_str().ok()?;
        GatewayAdmin::named(named)
    }

    fn read(file: &Path) -> anyhow::Result<Changes> {
        match std::fs::read(file) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Changes::default()),
            Err(error) => Err(error.into()),
        }
    }

    /// Add what the gateway this box joined changed. A failure is logged and
    /// stops nothing: the change is already made.
    pub(crate) fn add(backend: &IoLosos, made: Vec<(Option<GatewayAdmin>, What)>) {
        let added = backend.serialized(|appliance| {
            let gateway = appliance.load_state()?.managed_by().clone();
            let gateway = gateway.unwrap_or_default();
            let now = u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0);
            let file = Self::file(appliance);
            let mut log = Self::read(&file)?;
            let entry = |(by, what)| Change::new(now, gateway.clone(), by, what);
            log.add(made.into_iter().map(entry));
            atomic_write(&file, &serde_json::to_vec(&log)?)
        });
        if let Err(error) = added {
            tracing::error!(?error, "the log of the gateway's changes was not written");
        }
    }

    /// `GET /api/edge/changes`: the entries, newest first.
    pub(crate) fn document(backend: &IoLosos) -> anyhow::Result<Value> {
        Ok(json!({ "changes": Self::read(&Self::file(backend))?.newest().collect::<Vec<_>>() }))
    }
}
