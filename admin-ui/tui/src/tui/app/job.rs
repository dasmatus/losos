//! The jobs a pane's button starts: one call to the host each, and what
//! to say and fetch again once it answers.

use crate::problem::Problem;
use serde_json::{json, Value};

use super::super::model::Job;
use super::super::panes;
use super::super::resources::Read;
use crate::envelope::Transport;
use crate::graph::Ask;
use crate::i18n::format_bytes;
use crate::tr;

impl Job {
    /// Run one job against the host: what to say when it is done, and which
    /// reads to fetch again.
    /// # Errors
    /// When the host refuses the job or cannot be reached.
    pub fn run(&self, transport: &dyn Transport) -> Result<(Option<String>, Vec<Read>), String> {
        let post =
            |path: &str, body: Value| transport.post(path, body).map_err(Problem::into_message);
        let mutate = |ask: Ask, variables: Value| {
            transport
                .mutate(ask, variables)
                .map_err(Problem::into_message)
        };
        Ok(match self {
            // The app runs this one itself: it writes to this computer.
            Job::SetUp(_) => (None, Vec::new()),
            Job::Grow => {
                let grown = mutate(Ask::StorageGrow, Value::Null)?;
                let said = if grown["grew"] == Value::Bool(true) {
                    tr!(
                        "tui.storage.grew",
                        size = format_bytes(grown["afterBytes"].as_f64())
                    )
                } else {
                    crate::i18n::t("tui.storage.notGrown")
                };
                (Some(said), vec![Read::Box(Ask::Storage)])
            }
            Job::AddDisk { path, confirm } => {
                let added = mutate(
                    Ask::StorageDiskAdd,
                    json!({ "input": { "path": path, "confirm": confirm } }),
                )?;
                let said = if added["grow"]["grew"] == Value::Bool(true) {
                    tr!(
                        "tui.storage.grew",
                        size = format_bytes(added["grow"]["afterBytes"].as_f64())
                    )
                } else {
                    crate::i18n::t("tui.storage.notGrown")
                };
                (
                    Some(said),
                    vec![Read::Box(Ask::Storage), Read::Box(Ask::StorageDisks)],
                )
            }
            Job::RemoveApp(release) => {
                mutate(Ask::AppRemove, json!({ "input": { "release": release } }))?;
                (
                    Some(tr!("tui.apps.removing", name = release.clone())),
                    vec![Read::Box(Ask::AppsList)],
                )
            }
            Job::SyncConfig => {
                mutate(Ask::ConfigSync, Value::Null)?;
                (
                    Some(crate::i18n::t("tui.history.synced")),
                    vec![Read::Box(Ask::ConfigHistory)],
                )
            }
            Job::UpdateConfig => {
                let answer = mutate(Ask::ConfigUpdateNow, Value::Null)?;
                let took = answer["job"].as_str().is_some_and(|j| !j.is_empty());
                (
                    Some(crate::i18n::t(if took {
                        "history.update.building"
                    } else {
                        "history.update.nothing"
                    })),
                    vec![Read::Box(Ask::ConfigHistory), Read::Box(Ask::BoxStatus)],
                )
            }
            Job::RunBackup => {
                mutate(Ask::BackupRun, Value::Null)?;
                (
                    Some(crate::i18n::t("panes.backup.runs.running")),
                    vec![Read::Box(Ask::BackupStatus)],
                )
            }
            Job::Reconcile => {
                let answer = post("/reconcile", Value::Null)?;
                let said = panes::str_of(&answer["message"])
                    .map_or_else(|| crate::i18n::t("tui.edge.reconciled"), str::to_string);
                (Some(said), vec![Read::EdgeOverview])
            }
            Job::SetSecret { name, value } => {
                post("/secrets", json!({ "name": name, "value": value }))?;
                (
                    Some(tr!("tui.edge.secretSet", name = name.clone())),
                    vec![Read::EdgeSecrets],
                )
            }
            Job::SetEdgePath { url } => {
                mutate(Ask::EdgePath, json!({ "input": { "url": url } }))?;
                (
                    Some(crate::i18n::t(if url.is_some() {
                        "panes.mesh.edge.connected"
                    } else {
                        "panes.mesh.edge.forget"
                    })),
                    vec![Read::Box(Ask::EdgeStatus)],
                )
            }
        })
    }
}
