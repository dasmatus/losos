//! An app the owner installs from a Compose file in the LosOS app format:
//! the record lososd keeps, the port it gets, and the job that runs it.
//!
//! Every app runs as `notshared`, rootless, as one Podman quadlet per
//! service ([`crate::compose`] shapes the file, `modules/apps/` writes
//! the units). Apps for the `shared` and `kindashared` sides come from
//! Docker Hub through the store (`crate::store`), not from here.
//!
//! The rules the shaping keeps: the host network, the app's own user, no
//! capabilities, its data in that user's domain, a port from 1024 up that
//! the box does not keep for itself. Traefik reaches the app on its LAN port.

mod compose_request;
mod model;
mod ports;

pub use compose_request::*;
pub use model::*;
pub use ports::*;

use crate::losos::Losos;
use serde_json::{json, Value};

// ── Commands ──────────────────────────────────────────────────────────────

/// The phase the page should show: a busy record whose job is gone stopped
/// before it could say how it ended.
fn effective<L: Losos>(l: &mut L, mut r: Record) -> Record {
    if r.phase.busy() && !l.app_job_active(&r.release) {
        r.phase = Phase::Failed;
        if r.message.is_none() {
            r.message = Some("The job stopped before it finished.".to_string());
        }
    }
    r
}

fn record_json(r: &Record) -> Value {
    json!({
        "release": r.release,
        "kind": r.kind,
        "title": r.title,
        "runAs": r.run_as,
        "frontPort": r.front_port,
        "appPort": r.app_port,
        "phase": r.phase,
        "message": r.message,
        "updatedAt": r.updated_at,
    })
}

/// `GET /api/apps`: what is installed, and whether anything can be.
pub(crate) fn cmd_apps<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    if l.apps_config().is_none() {
        return Ok(json!({ "available": false, "reason": "off", "apps": [] }));
    }
    let mut apps = Vec::new();
    for r in l.load_app_records()? {
        let r = effective(l, r);
        apps.push(record_json(&r));
    }
    Ok(json!({ "available": true, "apps": apps }))
}

/// `POST /api/apps/compose`: install an app from a Compose file, or change
/// one installed that way under the same name. It runs as `notshared`, on
/// Podman (`crate::compose`); the job checks the file and says what it
/// refused.
pub(crate) fn cmd_app_compose<L: Losos>(l: &mut L, req: &ComposeRequest) -> anyhow::Result<Value> {
    let Some(config) = l.apps_config() else {
        return conflict("This box runs no apps of its own, so it cannot install one.");
    };
    config.check_name(&req.release)?;
    let records = l.load_app_records()?;
    if let Some(old) = records.iter().find(|r| r.release == req.release) {
        if old.kind != AppKind::Compose {
            return conflict(format!(
                "Another app is already called {}. Choose a different name.",
                req.release
            ));
        }
        if l.app_job_active(&req.release) {
            return conflict(format!(
                "{} is still being changed. Wait for it to finish.",
                req.release
            ));
        }
    }
    let Some(front_port) = allocate_port(config.ports, &records, &req.release) else {
        return conflict("This box has no room for another app. Remove one first.");
    };
    let record = Record {
        release: req.release.clone(),
        kind: AppKind::Compose,
        title: req.title.clone(),
        run_as: RunAs::Notshared,
        front_port,
        app_port: records
            .iter()
            .find(|r| r.release == req.release)
            .and_then(|r| r.app_port),
        phase: Phase::Installing,
        message: None,
        updated_at: l.now(),
    };
    l.save_app_source(&req.release, &req.compose, &req.files)?;
    l.save_app_record(&record)?;
    l.start_app_job(&record.release, Action::Install)?;
    Ok(record_json(&record))
}

/// `POST /api/apps/remove`: take an app off the box. Its files stay in the
/// user's data domain, so installing it again under the same name finds them.
pub(crate) fn cmd_app_remove<L: Losos>(l: &mut L, release: &str) -> anyhow::Result<Value> {
    validate_release(release)?;
    let Some(config) = l.apps_config() else {
        return conflict("This box runs no apps of its own.");
    };
    if config.builtin.iter().any(|b| b == release) {
        return conflict(format!("{release} is one of the box's own apps and stays."));
    }
    let Some(mut record) = l
        .load_app_records()?
        .into_iter()
        .find(|r| r.release == release)
    else {
        return invalid(format!("No app here is called {release}."));
    };
    if l.app_job_active(release) {
        return conflict(format!(
            "{release} is still being changed. Wait for it to finish."
        ));
    }
    record.phase = Phase::Removing;
    record.message = None;
    record.updated_at = l.now();
    l.save_app_record(&record)?;
    l.start_app_job(release, Action::Remove)?;
    Ok(record_json(&record))
}

/// What a job does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Install,
    Remove,
}

impl Action {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Action::Install => "install",
            Action::Remove => "remove",
        }
    }
}

/// The transient unit a job runs in. One per app, so a second job for the
/// same app cannot start while the first runs.
#[must_use]
pub fn job_unit(release: &str) -> String {
    format!("losos-app-{release}.service")
}

#[cfg(test)]
mod tests;
