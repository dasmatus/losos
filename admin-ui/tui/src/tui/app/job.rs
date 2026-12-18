//! The jobs a pane's button starts: one call to the host each, and what
//! to say and fetch again once it answers.

use serde_json::{json, Value};

use super::super::model::Job;
use super::super::panes;
use crate::envelope::Transport;
use crate::i18n::format_bytes;
use crate::tr;

impl Job {
    /// Run one job against the host: what to say when it is done, and which
    /// reads to fetch again.
    /// # Errors
    /// When the host refuses the job or cannot be reached.
    pub fn run(
        &self,
        transport: &dyn Transport,
    ) -> Result<(Option<String>, Vec<&'static str>), String> {
        let post = |path: &str, body: Value| transport.post(path, body).map_err(|p| p.message);
        Ok(match self {
            // The app runs this one itself: it writes to this computer.
            Job::SetUp(_) => (None, Vec::new()),
            Job::Grow => {
                let grown = post("/api/grow", Value::Null)?;
                let said = if grown["grew"] == Value::Bool(true) {
                    tr!(
                        "tui.storage.grew",
                        size = format_bytes(grown["afterBytes"].as_f64())
                    )
                } else {
                    crate::i18n::t("tui.storage.notGrown")
                };
                (Some(said), vec!["/api/storage"])
            }
            Job::AddDisk { path, confirm } => {
                let added = post(
                    "/api/storage/disks",
                    json!({ "path": path, "confirm": confirm }),
                )?;
                let said = if added["grow"]["grew"] == Value::Bool(true) {
                    tr!(
                        "tui.storage.grew",
                        size = format_bytes(added["grow"]["afterBytes"].as_f64())
                    )
                } else {
                    crate::i18n::t("tui.storage.notGrown")
                };
                (Some(said), vec!["/api/storage", "/api/storage/disks"])
            }
            Job::RemoveApp(release) => {
                post("/api/apps/remove", json!({ "release": release }))?;
                (
                    Some(tr!("tui.apps.removing", name = release.clone())),
                    vec!["/api/apps"],
                )
            }
            Job::SyncConfig => {
                post("/api/config/sync", Value::Null)?;
                (
                    Some(crate::i18n::t("tui.history.synced")),
                    vec!["/api/config"],
                )
            }
            Job::UpdateConfig => {
                let answer = post("/api/config/update", Value::Null)?;
                let took = answer["job"].as_str().is_some_and(|j| !j.is_empty());
                (
                    Some(crate::i18n::t(if took {
                        "history.update.building"
                    } else {
                        "history.update.nothing"
                    })),
                    vec!["/api/config", "/api/status"],
                )
            }
            Job::RunBackup => {
                post("/api/backup/run", Value::Null)?;
                (
                    Some(crate::i18n::t("panes.backup.runs.running")),
                    vec!["/api/backup"],
                )
            }
            Job::Reconcile => {
                let answer = post("/reconcile", Value::Null)?;
                let said = panes::str_of(&answer["message"])
                    .map_or_else(|| crate::i18n::t("tui.edge.reconciled"), str::to_string);
                (Some(said), vec!["/overview"])
            }
            Job::SetSecret { name, value } => {
                post("/secrets", json!({ "name": name, "value": value }))?;
                (
                    Some(tr!("tui.edge.secretSet", name = name.clone())),
                    vec!["/secrets"],
                )
            }
            Job::SetEdgePath { url } => {
                post("/api/edge/path", json!({ "url": url }))?;
                (
                    Some(crate::i18n::t(if url.is_some() {
                        "panes.mesh.edge.connected"
                    } else {
                        "panes.mesh.edge.forget"
                    })),
                    vec!["/api/edge"],
                )
            }
        })
    }
}
