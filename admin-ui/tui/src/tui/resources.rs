//! The reads a pane needs, fetched when the pane opens and again on `r`.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::envelope::Transport;
use crate::graph::Ask;

/// One thing a pane reads from its host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Read {
    /// Whether the box is up. It answers before sign-in, so it is a route.
    Health,
    EdgeOverview,
    EdgeSecrets,
    /// A question to the box's GraphQL API.
    Box(Ask),
}

impl Read {
    /// Ask the host, whatever it says.
    pub fn fetch(self, transport: &dyn Transport) -> Resource {
        let route = |path: &str| transport.request("GET", path, Value::Null);
        let answer = match self {
            Read::Health => route("/api/health"),
            Read::EdgeOverview => route("/overview"),
            Read::EdgeSecrets => route("/secrets"),
            Read::Box(ask) => transport.ask(&ask.with(Value::Null)),
        };
        match answer {
            Ok(answer) if answer.ok() => Resource::Ok(answer.into_body()),
            Ok(answer) => Resource::Error {
                message: answer.error_text(),
                status: Some(answer.status()),
            },
            Err(problem) => Resource::Error {
                message: problem.into_message(),
                status: None,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Resource {
    Loading,
    Ok(Value),
    Error {
        message: String,
        status: Option<u16>,
    },
}

impl Resource {
    #[must_use]
    pub fn data(&self) -> Option<&Value> {
        match self {
            Resource::Ok(v) => Some(v),
            _ => None,
        }
    }
}

static LOADING: Resource = Resource::Loading;

#[derive(Debug, Default)]
pub struct Resources {
    store: HashMap<Read, Resource>,
    asked: HashSet<Read>,
}

impl Resources {
    #[must_use]
    pub fn get(&self, read: Read) -> &Resource {
        self.store.get(&read).unwrap_or(&LOADING)
    }

    /// The ones of `reads` not fetched yet, marked as asked for.
    pub fn take_unasked(&mut self, reads: &[Read]) -> Vec<Read> {
        let new = reads.iter().filter(|read| self.asked.insert(**read));
        new.copied().collect()
    }

    pub fn mark_asked(&mut self, read: Read) {
        self.asked.insert(read);
    }

    pub fn put(&mut self, read: Read, resource: Resource) {
        self.store.insert(read, resource);
    }
}
