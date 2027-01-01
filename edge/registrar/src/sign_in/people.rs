//! The box's half: its accounts, read from the file lososd writes.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Deserialize;

use super::report::Size;
use super::{Digest, Report};

/// The parts of `users.yml` (JSON, which is YAML) an edge is told about.
#[derive(Deserialize)]
struct Document {
    #[serde(default)]
    users: BTreeMap<String, Account>,
}

#[derive(Deserialize)]
struct Account {
    #[serde(default)]
    disabled: bool,
}

/// What the announcer knows of the edge's sign-in and of this box's people.
#[derive(Debug, Default)]
pub struct People {
    asked: AtomicBool,
}

impl People {
    /// Remember whether the edge's answer to a heartbeat asked for accounts.
    /// An edge that does not serve sign-in never hears of them.
    pub fn heard(&self, answer: Option<&str>) {
        let asked = answer
            .and_then(|body| serde_json::from_str::<serde_json::Value>(body).ok())
            .and_then(|said| said.get("signIn")?.as_bool())
            .unwrap_or(false);
        self.asked.store(asked, Ordering::Relaxed);
    }

    /// The report for the next heartbeat; `None` when the edge did not ask,
    /// or this box has no people file yet.
    pub async fn report(
        &self,
        file: Option<&str>,
        lan: Option<&str>,
        token: &str,
    ) -> Option<Report> {
        if !self.asked.load(Ordering::Relaxed) {
            return None;
        }
        let text = tokio::fs::read_to_string(file?).await.ok()?;
        Self::read(&text, lan?, token)
    }

    /// The report out of the people file's `text`, disabled accounts left out.
    #[must_use]
    pub fn read(text: &str, lan: &str, token: &str) -> Option<Report> {
        let document: Document = serde_json::from_str(text).ok()?;
        let people = document
            .users
            .iter()
            .filter(|(_, account)| !account.disabled)
            .take(Size::People as usize)
            .map(|(name, _)| Digest::account(token, name))
            .collect();
        let report = Report::build()
            .lan(lan.trim().to_ascii_lowercase())
            .people(people)
            .done();
        report.is_sound().then_some(report)
    }
}
