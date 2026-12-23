//! Jobs rented from the mesh, as the box asks its edge for them.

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
    pub(super) fn route(&self) -> (&'static str, &'static str) {
        let path = match self {
            Self::Rent { .. } => "/market/compute/rent",
            Self::Jobs => "/market/compute/jobs",
            Self::Logs { .. } => "/market/compute/jobs/logs",
            Self::Stop { .. } => "/market/compute/jobs/stop",
        };
        ("POST", path)
    }

    pub(super) fn validate(&self) -> Result<(), &'static str> {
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

    pub(super) fn extra(&self) -> Value {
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

#[cfg(test)]
mod tests {
    use super::{Ask, Compute};
    use crate::market::Op;
    use serde_json::{json, Value};

    fn rent(vcpu: u32) -> Op {
        let ask = Ask {
            image: "alpine@sha256:0".into(),
            vcpu,
            memory_mib: 512,
            max_seconds: 60,
            command: vec!["true".into()],
        };
        Op::Compute(Compute::Rent { ask, paid: true })
    }

    #[test]
    fn a_rent_says_what_the_edge_reads() {
        let op = rent(1);
        assert!(op.validate().is_ok());
        let sent: Value = serde_json::from_str(&op.body("box", "tok").unwrap()).unwrap();
        assert_eq!(
            sent,
            json!({
                "appliance_id": "box", "token": "tok", "image": "alpine@sha256:0",
                "vcpu": 1, "memoryMib": 512, "maxSeconds": 60, "command": ["true"],
                "paid": true,
            })
        );
        assert!(rent(0).validate().is_err());
    }

    #[test]
    fn a_job_is_named_by_its_id_alone() {
        let logs = |job: &str| Op::Compute(Compute::Logs { job: job.into() }).validate();
        assert!(logs("rent-0a1b").is_ok());
        assert!(logs("").is_err());
        assert!(logs("../rent").is_err());
    }
}
