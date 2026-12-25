//! What lososd keeps for each app: its name, the account it runs as, its
//! kind and its phase.

use super::{Invalid, RunAs};
use alloc::{format, string::String};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Where an installed app came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppKind {
    /// A Helm chart from before apps were Compose only. Such an app can
    /// only be removed: the job deletes its namespace in the cluster.
    #[default]
    Chart,
    /// A Compose file in the LosOS app format ([`crate::compose`]): made by
    /// the AI builder, pasted by the owner, or one of the box's own.
    Compose,
}

/// Where an app is in its life. The job writes `running` or `failed` when it
/// ends; lososd writes the other two when it starts one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Installing,
    Running,
    Failed,
    Removing,
}

impl Phase {
    /// A job is meant to be running in this phase.
    #[must_use]
    pub fn busy(self) -> bool {
        matches!(self, Phase::Installing | Phase::Removing)
    }
}

/// One installed app, as `<apps dir>/<release>/app.json`. The install job
/// reads it and writes the outcome back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub release: String,
    #[serde(default)]
    pub kind: AppKind,
    /// The name the page shows for a [`AppKind::Compose`] app.
    #[serde(default)]
    pub title: Option<String>,
    pub run_as: RunAs,
    /// The port Traefik forwards to the app, from `losos.apps.ports`.
    pub front_port: u16,
    /// The port the app listens on, once the job has shaped its file.
    #[serde(default)]
    pub app_port: Option<u16>,
    pub phase: Phase,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub updated_at: u64,
}

impl Record {
    /// A release name: a DNS label, short enough for the namespace prefix.
    /// The pins plugin takes the same names, so the rule is in `losos-names`.
    ///
    /// # Errors
    /// The sentence that says what a name may be.
    pub fn check_release(name: &str) -> Result<(), Invalid> {
        if losos_names::release(name) {
            return Ok(());
        }
        Err(Invalid(format!(
            "Name the app with small letters, digits and dashes, starting with a letter, \
             at most {} characters.",
            losos_names::MAX_RELEASE_CHARS
        )))
    }

    /// The record of the app called `release`.
    #[must_use]
    pub fn of<'a>(records: &'a [Self], release: &str) -> Option<&'a Self> {
        records.iter().find(|record| record.release == release)
    }

    /// The record of an app whose job is gone although it was busy: the job
    /// stopped before it could say how it ended.
    #[must_use]
    pub fn abandoned(mut self) -> Self {
        self.phase = Phase::Failed;
        self.message
            .get_or_insert_with(|| "The job stopped before it finished.".into());
        self
    }

    /// The record as the app's removal starts at `now`.
    #[must_use]
    pub fn removing(self, now: u64) -> Self {
        Self {
            phase: Phase::Removing,
            message: None,
            updated_at: now,
            ..self
        }
    }

    /// What the page is sent.
    #[must_use]
    pub fn view(&self) -> Value {
        json!({
            "release": self.release,
            "kind": self.kind,
            "title": self.title,
            "runAs": self.run_as,
            "frontPort": self.front_port,
            "appPort": self.app_port,
            "phase": self.phase,
            "message": self.message,
            "updatedAt": self.updated_at,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Record;

    #[test]
    fn release_names_are_dns_labels() {
        assert!(Record::check_release("jellyfin").is_ok());
        assert!(Record::check_release("my-app-2").is_ok());
        let long = "a".repeat(losos_names::MAX_RELEASE_CHARS + 1);
        for bad in ["", "2app", "App", "app-", "a_b", &long] {
            assert!(Record::check_release(bad).is_err(), "{bad}");
        }
    }
}
