//! [`JobEngine`] over a Docker daemon's Engine API.

use losos_jobs::{Logs, Place, Record, Seen};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde_json::{json, Value};

use super::{JobBox, JobEngine};
use crate::docker::{Daemon, Engine, Swarm};

/// How much of a job's output is kept.
enum Tail {
    Lines,
    Bytes,
}

impl Tail {
    fn most(&self) -> u32 {
        match self {
            Self::Lines => 2000,
            Self::Bytes => 64 << 10,
        }
    }
}

impl Daemon {
    /// The entries of the list at `path` that `filters` keeps.
    fn filtered(&self, path: &str, filters: &Value) -> anyhow::Result<Value> {
        let filters = filters.to_string();
        let filters = utf8_percent_encode(&filters, NON_ALPHANUMERIC);
        self.expect_ok("GET", &format!("{path}?filters={filters}"), None)
    }

    fn too_long(why: &anyhow::Error) -> bool {
        why.downcast_ref::<std::io::Error>()
            .is_some_and(|why| why.kind() == std::io::ErrorKind::FileTooLarge)
    }

    fn job_box(node: &Value) -> Option<JobBox> {
        let about = &node["Description"];
        let word = |value: &Value| value.as_str().unwrap_or_default().to_string();
        let size = &about["Resources"];
        let vcpus = size["NanoCPUs"].as_u64().unwrap_or_default() / 1_000_000_000;
        let memory = size["MemoryBytes"].as_u64().unwrap_or_default();
        let label = about["Engine"]["Labels"]["losos.node"].as_str()?;
        Some(JobBox {
            node: label.to_string(),
            name: word(&about["Hostname"]),
            ready: node["Status"]["State"] == "ready" && node["Spec"]["Availability"] == "active",
            vcpus,
            memory_mib: memory >> 20,
        })
    }
}

impl JobEngine for Daemon {
    fn boxes(&self) -> anyhow::Result<Option<Vec<JobBox>>> {
        if !matches!(self.swarm()?, Swarm::Manager { .. }) {
            return Ok(None);
        }
        let nodes = self.expect_ok("GET", "/nodes", None)?;
        let nodes = nodes.as_array().into_iter().flatten();
        Ok(Some(nodes.filter_map(Self::job_box).collect()))
    }

    fn start(&self, job: &Record) -> anyhow::Result<()> {
        let place = Place {
            name: &job.id,
            node: &job.node,
            // The window is what strangers may use; the owner always may.
            windowed: false,
            labels: &[("losos.job.owner", &job.owner)],
        };
        let spec = place.spec(&job.ask);
        let (status, answer) = self.call("POST", "/services/create", Some(&spec))?;
        if status != 201 {
            let said = answer["message"].as_str().unwrap_or_default();
            anyhow::bail!("Docker did not take the job: {status}: {said}");
        }
        Ok(())
    }

    fn names(&self) -> anyhow::Result<Vec<String>> {
        let filters = json!({ "label": [Place::marker()] });
        let services = self.filtered("/services", &filters)?;
        let services = services.as_array().into_iter().flatten();
        Ok(services
            .filter_map(|service| service["Spec"]["Name"].as_str().map(str::to_string))
            .collect())
    }

    fn look(&self, id: &str) -> anyhow::Result<Seen> {
        let tasks = self.filtered("/tasks", &json!({ "service": [id] }))?;
        Ok(Seen::read(&tasks))
    }

    fn logs(&self, id: &str) -> anyhow::Result<Logs> {
        let most = usize::try_from(Tail::Bytes.most())?;
        for tail in Logs::tails(Tail::Lines.most()) {
            let path = format!("/services/{id}/logs?stdout=true&stderr=true&tail={tail}");
            match self.raw("GET", &path, None) {
                Ok((200, raw)) => return Ok(Logs::read(&raw, most)),
                Ok((404, _)) => return Ok(Logs::read(&[], 0)),
                Ok((status, _)) => anyhow::bail!("GET {path}: {status}"),
                Err(why) if Self::too_long(&why) => {}
                Err(why) => return Err(why),
            }
        }
        anyhow::bail!("the last line of {id} is too long to read")
    }

    fn remove(&self, id: &str) -> anyhow::Result<()> {
        let (status, answer) = self.call("DELETE", &format!("/services/{id}"), None)?;
        if status != 200 && status != 404 {
            anyhow::bail!("DELETE /services/{id}: {status}: {answer}");
        }
        Ok(())
    }
}
