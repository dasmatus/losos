//! How the last start of a service went, as the job that did it wrote down.

use losos_repair_core::Kind;
use serde_json::Value;

use super::OnBox;
use crate::apps::{Action, Phase, Record};
use crate::losos::Losos;

/// Where the last start is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Job {
    /// Not over, or not begun.
    Busy,
    Worked,
    Failed,
}

impl OnBox {
    /// The app's file cannot be changed until this start is over. A Store
    /// service says so in its state.
    pub(super) fn is_starting(&self, kind: Kind, id: &str) -> bool {
        kind == Kind::App && self.job(kind, id) == Job::Busy
    }

    pub(super) fn job(&self, kind: Kind, id: &str) -> Job {
        match kind {
            Kind::App => {
                let job = self
                    .backend()
                    .serialized(|losos| Ok(Self::app_job(losos, id)));
                job.unwrap_or(Job::Busy)
            }
            Kind::Store => {
                let raw = std::fs::read(self.deploy_file(id)).unwrap_or_default();
                Self::store_job(&serde_json::from_slice(&raw).unwrap_or_default())
            }
        }
    }

    fn app_job<L: Losos + ?Sized>(losos: &mut L, id: &str) -> Job {
        let records = losos.load_app_records().unwrap_or_default();
        match Record::of(&records, id).map(Record::phase) {
            Some(Phase::Running) => Job::Worked,
            Some(Phase::Installing) if losos.app_job_active(id) => Job::Busy,
            _ => Job::Failed,
        }
    }

    pub(super) fn store_job(deploy: &Value) -> Job {
        match deploy["phase"].as_str() {
            Some("running") => Job::Worked,
            Some("failed") => Job::Failed,
            _ => Job::Busy,
        }
    }

    /// The units whose log a repair reads for this service.
    pub(super) fn unit(kind: Kind, id: &str) -> String {
        match kind {
            Kind::App => Action::unit(id),
            Kind::Store => format!("losos-store-stack@{id}"),
        }
    }
}
