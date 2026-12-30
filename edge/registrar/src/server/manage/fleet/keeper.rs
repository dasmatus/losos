//! Keeping the boxes in step with the gateway's settings.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::http::{HeaderValue, Method, StatusCode};
use serde_json::{json, Map, Value};

use super::super::{AppState, Manage, ManagedBox};
use crate::action::Action;

/// How far a box is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
enum Step {
    /// It has every setting the gateway decided.
    Current,
    /// It is rebuilding, or still has to take a change.
    #[default]
    Waiting,
    /// It refused a change or could not build it, with the box's sentence.
    Failed(String),
}

/// What a box last said.
#[derive(Debug, Clone, Default)]
pub(super) struct Seen {
    options: Vec<Value>,
    step: Step,
    /// The change last sent. While the box still lacks it, it is not sent
    /// again until it differs, or a box that cannot keep it would rebuild
    /// without end.
    sent: Option<Map<String, Value>>,
}

impl Seen {
    pub(super) fn options(&self) -> &[Value] {
        &self.options
    }

    /// The box as the page lists it. One that is not `managed` now is off,
    /// out of reach, or left.
    pub(super) fn row(&self, managed: bool) -> Value {
        let (state, message) = match &self.step {
            _ if !managed => ("offline", None),
            Step::Current => ("inStep", None),
            Step::Waiting => ("waiting", None),
            Step::Failed(why) => ("failed", Some(why)),
        };
        json!({ "state": state, "message": message })
    }
}

/// Compares every managed box with the settings, and sends what differs.
pub(in crate::server::manage) struct Keeper {
    state: AppState,
    manage: Arc<Manage>,
    id: String,
}

impl Keeper {
    fn pause() -> Duration {
        Duration::from_secs(15)
    }

    /// For as long as the registrar runs.
    pub(in crate::server::manage) async fn run(state: &AppState, manage: &Arc<Manage>) {
        loop {
            let ttl = state.opts.heartbeat_ttl();
            let mut boxes = tokio::task::JoinSet::new();
            for id in manage.managed_now(ttl) {
                let keeper = Keeper {
                    state: state.clone(),
                    manage: manage.clone(),
                    id,
                };
                boxes.spawn(async move { keeper.visit().await });
            }
            while boxes.join_next().await.is_some() {}
            let wake = manage.fleet.changed.notified();
            let _ = tokio::time::timeout(Self::pause(), wake).await;
        }
    }

    /// Look at one box and bring it in step. A box that does not answer keeps
    /// what it last said; the next round asks again.
    async fn visit(&self) {
        let Ok(found) = ManagedBox::find(&self.state, &self.manage, &self.id).await else {
            return;
        };
        self.manage.people.visit(&self.id, &found).await;
        let Some(options) = Self::read(&found, "site").await else {
            return;
        };
        let Value::Array(options) = options["options"].clone() else {
            return;
        };
        let status = Self::read(&found, "status").await.unwrap_or_default();
        let settings = self.manage.fleet.settings.lock().await.clone();
        let behind = settings.behind(&self.id, &options);
        let fleet = &self.manage.fleet;
        let earlier = fleet.with_seen(|seen| seen.get(&self.id).cloned().unwrap_or_default());
        let mut seen = Seen {
            options,
            step: Step::Current,
            sent: None,
        };
        if status["state"] == "building" {
            seen.step = Step::Waiting;
            seen.sent = earlier.sent;
        } else if !behind.is_empty() && earlier.sent.as_ref() == Some(&behind) {
            seen.step = match earlier.step {
                Step::Failed(why) => Step::Failed(why),
                _ => Step::Failed("the box took the settings and does not have them".to_string()),
            };
            seen.sent = earlier.sent;
        } else if !behind.is_empty() {
            let by = settings.deciders(&self.id, &behind);
            (seen.step, seen.sent) = self.send(&found, behind, by).await;
        } else if status["state"] == "failed" {
            seen.step = Step::Failed(Self::sentence(&status["message"]));
        }
        fleet.with_seen(|all| all.insert(self.id.clone(), seen));
    }

    async fn read(found: &ManagedBox<'_>, path: &str) -> Option<Value> {
        let answer = found
            .ask(Method::GET, path, None, Bytes::new(), None)
            .await
            .ok()?;
        (answer.status() == StatusCode::OK).then(|| answer.json())
    }

    /// Send the box what it is `behind` on. It rebuilds, so it is in step
    /// only on a later visit.
    async fn send(
        &self,
        found: &ManagedBox<'_>,
        behind: Map<String, Value>,
        by: Map<String, Value>,
    ) -> (Step, Option<Map<String, Value>>) {
        let body = Bytes::from(json!({ "set": behind, "by": by }).to_string());
        let kind = HeaderValue::from_static("application/json");
        let Ok(answer) = found
            .ask(Method::POST, "site", Some(&kind), body, None)
            .await
        else {
            return (Step::Waiting, None);
        };
        if answer.status().is_success() {
            return (Step::Waiting, Some(behind));
        }
        if answer.status() != StatusCode::BAD_REQUEST {
            return (Step::Waiting, None);
        }
        let why = Self::sentence(&answer.json()["error"]);
        tracing::warn!(target: Action::Serve.target(), "managed {}: refused the settings: {why}", self.id);
        (Step::Failed(why), Some(behind))
    }

    fn sentence(said: &Value) -> String {
        said.as_str()
            .filter(|text| !text.is_empty())
            .unwrap_or("the box gave no reason")
            .to_string()
    }
}
