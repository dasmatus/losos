//! One report: the app it comes from, why, and where it stands.

use alloc::string::{String, ToString};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The apps a report can come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum App {
    Mail,
    Chat,
    Profile,
    Cloud,
    Git,
    Notes,
    Diagrams,
    Office,
    Calls,
}

impl App {
    pub(super) fn parse(text: &str) -> Option<App> {
        serde_json::from_value(Value::String(text.to_string())).ok()
    }

    /// Whether a moderator can hide something in this app from the queue:
    /// hold a mail, take a picture down.
    #[must_use]
    pub fn can_hide(self) -> bool {
        matches!(self, App::Mail | App::Chat | App::Profile)
    }
}

/// Why someone reported something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    Spam,
    Abuse,
    Sexual,
    /// A child being harmed. Kept apart from the rest all the way through.
    Child,
    Other,
}

impl Reason {
    pub(super) fn parse(text: &str) -> Option<Reason> {
        serde_json::from_value(Value::String(text.to_string())).ok()
    }
}

/// Where a report stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Open,
    /// The thing reported is hidden: mail held, a picture taken down.
    Hidden,
    /// Looked at; nothing wrong.
    Dismissed,
    /// Dealt with some other way, a mute or a word with the person.
    Resolved,
}

/// One report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(id, by, about, reference),
    copy(app, reason, state),
    set(state, handled_by, handled_at),
    edit(state),
    take(id),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    id: String,
    at: u64,
    /// Who reported it.
    by: String,
    app: App,
    /// Whom it is about, when the app knows.
    #[serde(default)]
    about: Option<String>,
    /// What it is about inside the app: never its content.
    #[serde(rename = "ref")]
    reference: String,
    reason: Reason,
    #[serde(default)]
    note: String,
    state: State,
    #[serde(default)]
    handled_by: Option<String>,
    #[serde(default)]
    handled_at: Option<u64>,
}

impl Report {
    /// Put reports in the queue's order: open first, a child being harmed
    /// first of all, then newest first.
    pub fn queue_order(reports: &mut [Report]) {
        reports.sort_by(|left, right| {
            let rank =
                |report: &Report| (report.state != State::Open, report.reason != Reason::Child);
            rank(left).cmp(&rank(right)).then(right.at.cmp(&left.at))
        });
    }

    /// What the log says of a new report: `spam in mail`.
    pub(super) fn words(&self) -> String {
        let reason = serde_json::to_value(self.reason).unwrap_or_default();
        let app = serde_json::to_value(self.app).unwrap_or_default();
        alloc::format!(
            "{} in {}",
            reason.as_str().unwrap_or(""),
            app.as_str().unwrap_or("")
        )
    }
}
