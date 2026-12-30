//! Bringing one box in step with the gateway's people.

use axum::body::Bytes;
use axum::http::{HeaderValue, Method, StatusCode};
use serde_json::{json, Value};

use super::super::{ManagedBox, Who};
use super::Crew;
use crate::action::Action;

/// What a box last said about its people, and why it did not take the
/// gateway's, if it did not.
#[derive(Debug, Clone, Default)]
pub(super) struct Seen {
    doc: Value,
    /// Whether it has the set as it is now.
    current: bool,
    refused: Option<String>,
}

impl Seen {
    pub(super) fn doc(&self) -> &Value {
        &self.doc
    }

    /// The box as the page lists it, in the words of the settings' list.
    pub(super) fn row(&self, managed: bool) -> Value {
        let state = match (managed, &self.refused, self.current) {
            (false, _, _) => "offline",
            (_, Some(_), _) => "failed",
            (_, None, true) => "inStep",
            (_, None, false) => "waiting",
        };
        json!({ "state": state, "message": self.refused })
    }
}

impl Crew {
    /// Look at the people of the box `id`, take over passwords set there, and
    /// send it the set when it has another. An older box has no such route
    /// and is left as it is.
    pub(in crate::server::manage) async fn visit(&self, id: &str, found: &ManagedBox<'_>) {
        let Some(doc) = Self::read(found, "people/managed").await else {
            return;
        };
        if doc["standalone"] != true {
            return;
        }
        self.passwords(found, &doc).await;
        let (digest, empty, body, by) = {
            let roster = self.roster.lock().await;
            let digest = roster.set().digest();
            let body = json!({ "digest": digest, "set": roster.set() });
            (digest, roster.is_empty(), body, roster.by().clone())
        };
        let has = doc["digest"].as_str();
        let current = has == Some(digest.as_str()) || (empty && has.is_none());
        let mut seen = Seen {
            doc,
            current,
            refused: None,
        };
        if !current {
            (seen.current, seen.refused) = Self::send(id, found, &body, by).await;
        }
        self.with_seen(|all| all.insert(id.to_string(), seen));
    }

    async fn read(found: &ManagedBox<'_>, path: &str) -> Option<Value> {
        let answer = found.ask(Method::GET, path, None, Bytes::new(), None);
        let answer = answer.await.ok()?;
        (answer.status() == StatusCode::OK).then(|| answer.json())
    }

    /// A person changes their password on the box they are at. The newest
    /// one goes to every box.
    async fn passwords(&self, found: &ManagedBox<'_>, doc: &Value) {
        for held in doc["people"].as_array().into_iter().flatten() {
            let (Some(name), Some(at)) = (held["name"].as_str(), held["passwordAt"].as_u64())
            else {
                continue;
            };
            let newer = {
                let roster = self.roster.lock().await;
                let kept = roster.set().people().get(name);
                kept.is_some_and(|person| at > person.password_at())
            };
            if !newer || held["shared"] != true {
                continue;
            }
            if let Some((hash, at)) = Self::password(found, name).await {
                let by = Who::Admin(name.to_string());
                let taken = self.change(&by, |roster| Ok(roster.newer_password(name, &hash, at)));
                if matches!(taken.await, Ok(true)) {
                    tracing::info!(target: Action::Serve.target(), "manage: {name} set a new password on a box; it goes to all of them");
                }
            }
        }
    }

    /// The hash of a password `name` set on this box, and when.
    pub(super) async fn password(found: &ManagedBox<'_>, name: &str) -> Option<(String, u64)> {
        let kept = Self::read(found, &format!("people/managed/{name}")).await?;
        Some((
            kept["password"].as_str()?.to_string(),
            kept["passwordAt"].as_u64()?,
        ))
    }

    /// Whether the box took the set, or its sentence why not.
    async fn send(
        id: &str,
        found: &ManagedBox<'_>,
        body: &Value,
        by: String,
    ) -> (bool, Option<String>) {
        let kind = HeaderValue::from_static("application/json");
        let body = Bytes::from(body.to_string());
        let who = Who::Admin(by);
        let asked = found.ask(
            Method::POST,
            "people/managed",
            Some(&kind),
            body,
            Some(&who),
        );
        let Ok(answer) = asked.await else {
            return (false, None);
        };
        if answer.status().is_success() {
            return (true, None);
        }
        let said = answer.json();
        let why = said["error"].as_str().unwrap_or("the box gave no reason");
        tracing::warn!(target: Action::Serve.target(), "managed {id}: did not take the people: {why}");
        (false, Some(why.to_string()))
    }
}
