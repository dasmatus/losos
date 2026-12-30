//! An app the owner installs from a Compose file in the LosOS app format:
//! the commands the admin pages call. The rules are `losos_apps_core::apps`;
//! [`crate::compose`] and `modules/apps/` run the app. Apps for the `shared`
//! and `kindashared` sides come through the store (`crate::store`).

pub use losos_apps_core::apps::{
    Action, AppKind, ComposeRequest, Config, Conflict, Invalid, Phase, Record, Refusal, RunAs,
    ShapeCtx,
};

use crate::losos::Losos;
use crate::store::StoreInstalled;
use serde_json::{json, Value};

/// `GET /api/apps`: what is installed, and whether anything can be.
pub(crate) fn cmd_apps<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    if l.apps_config().is_none() {
        return Ok(json!({ "available": false, "reason": "off", "apps": [] }));
    }
    let mut apps = Vec::new();
    for record in l.load_app_records()? {
        // A busy record whose job is gone stopped before it could say how it
        // ended.
        let gone = record.phase().busy() && !l.app_job_active(record.release());
        let record = if gone { record.abandoned() } else { record };
        apps.push(record.view());
    }
    Ok(json!({ "available": true, "apps": apps }))
}

/// `POST /api/apps/compose`: install an app from a Compose file, or change
/// one installed that way under the same name. It runs as `notshared`, on
/// Podman (`crate::compose`); the job checks the file and says what it
/// refused.
pub(crate) fn cmd_app_compose<L: Losos>(l: &mut L, req: &ComposeRequest) -> anyhow::Result<Value> {
    let Some(config) = l.apps_config() else {
        let why = "This box runs no apps of its own, so it cannot install one.";
        return Err(Conflict::new(why.into()).into());
    };
    config.check_name(req.release())?;
    let records = l.load_app_records()?;
    if req.replaces(&records)?.is_some() && l.app_job_active(req.release()) {
        return Err(Conflict::still_changing(req.release()).into());
    }
    let record = {
        let store = l.load_store()?;
        let held: Vec<u16> = store
            .installed()
            .iter()
            .flat_map(StoreInstalled::ports)
            .collect();
        config.installing(req, &records, &held, l.now())?
    };
    l.save_app_source(req.release(), req.compose(), req.files())?;
    l.save_app_record(&record)?;
    l.start_app_job(record.release(), Action::Install)?;
    Ok(record.view())
}

/// `POST /api/apps/remove`: take an app off the box. Its files stay in the
/// user's data domain, so installing it again under the same name finds them.
pub(crate) fn cmd_app_remove<L: Losos>(l: &mut L, release: &str) -> anyhow::Result<Value> {
    Record::check_release(release)?;
    let Some(config) = l.apps_config() else {
        return Err(Conflict::new("This box runs no apps of its own.".into()).into());
    };
    config.check_removable(release)?;
    let records = l.load_app_records()?;
    let Some(record) = Record::of(&records, release) else {
        return Err(Invalid::new(format!("No app here is called {release}.")).into());
    };
    if l.app_job_active(release) {
        return Err(Conflict::still_changing(release).into());
    }
    let record = record.clone().removing(l.now());
    l.save_app_record(&record)?;
    l.start_app_job(release, Action::Remove)?;
    Ok(record.view())
}

#[cfg(test)]
mod tests;
