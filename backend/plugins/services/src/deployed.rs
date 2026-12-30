//! One app or service on the box, before its Docker is asked about it.

use crate::{Deploy, Stacks};
use alloc::{
    format,
    string::{String, ToString},
};
use losos_states::State;
use serde_json::{json, Value};

/// Where it came from, which is also what its stack is called after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The owner's own, from a Compose file.
    App,
    /// The store's.
    Service,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Service => "service",
        }
    }

    fn stack(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Service => "store",
        }
    }
}

/// An app or a service, with how its last start went.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(account), build)]
pub struct Deployed {
    kind: Kind,
    /// The app's release, or the service's `ins-…`.
    id: String,
    name: String,
    account: String,
    /// The port of its page on the LAN, when it has one.
    front_port: Option<u16>,
    deploy: Deploy,
}

impl Deployed {
    /// An app, from its row in `GET /api/apps`. An app that names no port
    /// of its own has no page, whatever port the box keeps for it.
    #[must_use]
    pub fn app(row: &Value) -> Option<Self> {
        let release = row["release"].as_str()?;
        let page = row["appPort"].as_u64().and(row["frontPort"].as_u64());
        Some(Self {
            kind: Kind::App,
            id: release.to_string(),
            name: row["title"].as_str().unwrap_or(release).to_string(),
            account: row["runAs"].as_str()?.to_string(),
            front_port: page.and_then(|port| u16::try_from(port).ok()),
            deploy: Deploy::parse(row),
        })
    }

    /// A service, from its record in `store.json` and its deploy's file.
    /// `None` for what is not a service. Of its settings only the two ports
    /// are read.
    #[must_use]
    pub fn service(record: &Value, deploy: impl FnOnce(&str) -> Deploy) -> Option<Self> {
        if record["kind"].as_str() != Some("service") {
            return None;
        }
        let id = record["id"].as_str()?;
        let values = &record["values"];
        let page = values["port"].as_u64().and(values["frontPort"].as_u64());
        Some(Self {
            kind: Kind::Service,
            id: id.to_string(),
            name: record["name"].as_str().unwrap_or(id).to_string(),
            account: record["runAs"].as_str().unwrap_or("notshared").to_string(),
            front_port: page.and_then(|port| u16::try_from(port).ok()),
            deploy: deploy(id),
        })
    }

    fn stand(&self, docker: Option<&Stacks>) -> (State, Option<String>) {
        let said = self.deploy.message().clone();
        if self.deploy.is_leaving() {
            return (State::Removing, None);
        }
        let Some(stacks) = docker else {
            let word = match self.deploy.without_stack() {
                State::Stopped | State::Starting => State::Unknown,
                known => known,
            };
            return (word, said);
        };
        let Some(stack) = stacks.named(&format!("{}-{}", self.kind.stack(), self.id)) else {
            return (self.deploy.without_stack(), said);
        };
        match stack.state() {
            State::Failed => (State::Failed, stack.problem().or(said)),
            // An older version runs: the owner is told why.
            State::Running if self.deploy.went_back() => (State::Running, said),
            state => (state, None),
        }
    }

    /// The row of the answer, with `docker` the stacks of its account.
    #[must_use]
    pub fn row(&self, docker: Option<&Stacks>) -> Value {
        let (state, message) = self.stand(docker);
        json!({
            "key": format!("{}:{}", self.kind.as_str(), self.id),
            "kind": self.kind.as_str(),
            "id": self.id,
            "name": self.name,
            "runAs": self.account,
            "state": state,
            "message": message,
            "frontPort": self.front_port,
        })
    }
}
