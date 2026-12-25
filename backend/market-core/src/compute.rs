//! Jobs rented from the mesh, as the box asks its edge for them.

use alloc::string::String;
use alloc::vec;

use losos_jobs::{Ask, Rules};
use serde_json::{json, Value};

/// One call about rented jobs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Compute {
    /// Run a job on a seller's box, paid from this box's compute orders, or
    /// free on this box.
    Rent {
        ask: Ask,
        paid: bool,
    },
    /// This box's jobs, and what the edge lets a job use.
    Jobs,
    /// One job and the end of what it wrote.
    Logs {
        job: String,
    },
    Stop {
        job: String,
    },
}

impl Compute {
    pub(crate) fn route(&self) -> (&'static str, &'static str) {
        let path = match self {
            Self::Rent { .. } => "/market/compute/rent",
            Self::Jobs => "/market/compute/jobs",
            Self::Logs { .. } => "/market/compute/jobs/logs",
            Self::Stop { .. } => "/market/compute/jobs/stop",
        };
        ("POST", path)
    }

    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        match self {
            Self::Rent { ask, .. } => {
                // The edge holds the list of images; the rest is the same.
                let rules = Rules {
                    images: vec![ask.image.clone()],
                    memory_mib_per_vcpu: None,
                };
                ask.check(&rules).map_err(losos_jobs::Refusal::said)
            }
            Self::Jobs => Ok(()),
            Self::Logs { job } | Self::Stop { job } => {
                let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
                if !job.is_empty() && job.len() <= 64 && job.bytes().all(word) {
                    Ok(())
                } else {
                    Err("job is not a job's id")
                }
            }
        }
    }

    pub(crate) fn extra(&self) -> Value {
        match self {
            Self::Rent { ask, paid } => {
                let mut doc = json!(ask);
                doc["paid"] = json!(paid);
                doc
            }
            Self::Jobs => json!({}),
            Self::Logs { job } | Self::Stop { job } => json!({ "job": job }),
        }
    }
}
