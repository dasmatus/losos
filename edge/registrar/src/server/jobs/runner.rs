//! Jobs on the mesh's Docker Swarm.

use losos_jobs::{Logs, Place, Seen};
use serde_json::json;

use crate::engine::{Engine, EngineError, Services};
use crate::market::{MarketError, RentedJob};

/// How much of a job's output is read and kept.
enum Tail {
    Lines,
    ReadBytes,
    KeptBytes,
}

impl Tail {
    fn most(&self) -> u32 {
        match self {
            Self::Lines => 2000,
            Self::ReadBytes => 1 << 20,
            Self::KeptBytes => 64 << 10,
        }
    }

    fn bytes(&self) -> usize {
        usize::try_from(self.most()).unwrap_or(usize::MAX)
    }
}

/// Starts, reads and removes the services that jobs are.
pub(super) struct Runner<Any> {
    engine: Any,
}

impl<Any: Engine> Runner<Any> {
    pub(super) fn on(engine: Any) -> Self {
        Self { engine }
    }

    /// An engine's failure as the market tells it, and in the log in full.
    pub(super) fn down(why: &EngineError) -> MarketError {
        tracing::error!(target: "losos_registrar::market", "jobs: {why}");
        MarketError::Unavailable("the mesh's Docker does not take jobs right now")
    }

    /// Hand a job to the Swarm, on a box that has joined it.
    pub(super) async fn start(&self, job: &RentedJob) -> Result<(), MarketError> {
        let record = job.record();
        let nodes = self
            .engine
            .nodes_labelled("losos.node", record.node())
            .await
            .map_err(|why| Self::down(&why))?;
        if nodes.is_empty() {
            return Err(MarketError::Unavailable(
                "the box this job would run on has not joined the mesh",
            ));
        }
        let order = job
            .paid()
            .as_ref()
            .map_or("", |draw| draw.order_id().as_str());
        let labels = [
            ("losos.job.owner", record.owner().as_str()),
            ("losos.job.order", order),
        ];
        let place = Place::build()
            .name(record.id())
            .node(record.node())
            .windowed(true)
            .labels(&labels)
            .done();
        self.engine
            .create_service(place.spec(record.ask()))
            .await
            .map(|_| ())
            .map_err(|why| Self::down(&why))
    }

    /// The names of the rented jobs' services. lososd's own jobs carry the
    /// same label under other names, and are not this pass's to clear.
    pub(super) async fn names(&self) -> Result<Vec<String>, MarketError> {
        let services = self
            .engine
            .services_labelled(Place::marker())
            .await
            .map_err(|why| Self::down(&why))?;
        Ok(services
            .iter()
            .filter_map(|service| service["Spec"]["Name"].as_str())
            .filter(|name| name.starts_with("rent-"))
            .map(str::to_string)
            .collect())
    }

    /// One look at a job's tasks.
    pub(super) async fn look(&self, id: &str) -> Result<Seen, MarketError> {
        self.engine
            .list("/tasks", &json!({ "service": [id] }))
            .await
            .map(|tasks| Seen::read(&tasks.into()))
            .map_err(|why| Self::down(&why))
    }

    /// The end of what a job wrote; nothing when it never started.
    pub(super) async fn logs(&self, id: &str) -> Result<Logs, MarketError> {
        let mut raw = Vec::new();
        for lines in Logs::tails(Tail::Lines.most()) {
            let read = self.engine.service_logs(id, lines, Tail::ReadBytes.bytes());
            raw = match read.await {
                Ok(raw) => raw,
                Err(why) if why.is_gone() => return Ok(Logs::read(&[], 0)),
                Err(why) => return Err(Self::down(&why)),
            };
            // A full read was cut, and what is missing is the end.
            if raw.len() < Tail::ReadBytes.bytes() {
                break;
            }
        }
        Ok(Logs::read(&raw, Tail::KeptBytes.bytes()))
    }

    /// Take a job's service off the Swarm, which stops it if it runs.
    pub(super) async fn remove(&self, id: &str) -> Result<(), MarketError> {
        self.engine
            .remove(format!("/services/{id}"))
            .await
            .map_err(|why| Self::down(&why))
    }
}
