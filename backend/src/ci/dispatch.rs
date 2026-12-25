//! The dispatcher: from a push or the Run button to runs and jobs.
//!
//! An event names a commit, whose files say which workflows it starts
//! ([`start`]). A job whose `needs` are met ([`plan`]) goes to the edge's
//! queue or stays on this box; [`Ci::tick`] then follows the jobs. The
//! rules are `losos_ci_core::dispatch`'s. Checks are LosOS Repos' own.

mod advance;
mod claim;
mod desktop;
#[cfg(test)]
mod fakes;
mod files;
mod follow;
mod keep;
mod lending;
mod log;
mod plan;
mod report;
mod start;
mod stop;
mod submit;
#[cfg(test)]
mod tests;
mod upkeep;

pub use claim::Work;
pub use losos_ci_core::dispatch::{Cap, Incoming, Lend};

use super::db::Store;
use super::net::{Forge, Mesh};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

/// Read one event body. `None` for anything Mesh CI does not run on.
#[must_use]
pub fn parse_event(body: &Value) -> Option<Incoming> {
    Incoming::read(body)
}

/// Where a [`Ci`] lives: its folder, its box and what it lends.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Place {
    dir: PathBuf,
    box_id: String,
    server_url: String,
    private_on_mesh: bool,
    window: Option<(String, String)>,
}

#[derive(losos_fields::Fields)]
#[fields(get(store, mesh, forge, box_id, private_on_mesh, window), edit(store))]
pub struct Ci {
    store: Store,
    mesh: Box<dyn Mesh>,
    forge: Box<dyn Forge>,
    /// Logs and archives live here.
    dir: PathBuf,
    /// This box's id on the edge.
    box_id: String,
    /// `https://<box>/git`, the workflows' `github.server_url`.
    server_url: String,
    /// Private repositories' jobs may go to the mesh.
    private_on_mesh: bool,
    /// The compute window, for [`Lend::Window`].
    window: Option<(String, String)>,
    /// Box jobs whose run was cancelled while they ran.
    cancel: Mutex<HashSet<i64>>,
    /// When each running desktop job's computer last reported.
    heard: Mutex<HashMap<i64, Instant>>,
    /// One tick at a time.
    ticking: Mutex<()>,
    /// One planner at a time: two that both find a job unplanned both add it,
    /// and the run then has every job twice.
    advancing: Mutex<()>,
}

impl Ci {
    pub fn new(store: Store, mesh: Box<dyn Mesh>, forge: Box<dyn Forge>, place: Place) -> Ci {
        let Place {
            dir,
            box_id,
            server_url,
            private_on_mesh,
            window,
        } = place;
        Ci {
            store,
            mesh,
            forge,
            dir,
            box_id,
            server_url,
            private_on_mesh,
            window,
            cancel: Mutex::new(HashSet::new()),
            heard: Mutex::new(HashMap::new()),
            ticking: Mutex::new(()),
            advancing: Mutex::new(()),
        }
    }

    /// What `lock` guards, also after a thread that held it panicked.
    fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
        lock.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
