//! The line at the foot of the screen.

use super::super::form::Rebuild;
use super::super::model::Tone;
use super::super::resources::{Read, Resource};
use super::{message_or, App};
use crate::i18n::t;
use serde_json::Value;

impl App {
    pub(super) fn on_status(&mut self, status: &Value) {
        let job = status["job"].as_str();
        if let (Some(job), Some(ours)) = (job, self.form.job()) {
            if job != ours {
                self.poll_later();
                return;
            }
        }
        match status["state"].as_str() {
            Some("building" | "idle") => {
                if status["state"] == "building" {
                    self.form.set_rebuild(Some(Rebuild::new(
                        t("settings.form.applyingYours"),
                        message_or(status, "settings.form.buildingMessage"),
                    )));
                }
                self.poll_later();
            }
            state => {
                self.form.set_job(None);
                self.form.set_rebuild(None);
                if state == Some("done") {
                    self.say(
                        Tone::Ok,
                        t("settings.form.doneTitle"),
                        message_or(status, "settings.form.doneMessage"),
                    );
                    self.load_settings(false);
                } else {
                    self.say(
                        Tone::Crit,
                        t("settings.form.failedTitle"),
                        message_or(status, "settings.form.failedMessage"),
                    );
                }
            }
        }
    }

    /// The header's status line.
    #[must_use]
    pub fn status(&self) -> (String, Tone) {
        if let Some(r) = self.form.rebuild() {
            return (r.title().clone(), Tone::Accent);
        }
        let read = if self.is_box() {
            Read::Health
        } else {
            Read::EdgeOverview
        };
        match self.res.get(read) {
            Resource::Loading => (t("home.header.checking"), Tone::Muted),
            Resource::Ok(v) if !self.is_box() || v["ok"] == Value::Bool(true) => {
                (t("home.header.answering"), Tone::Ok)
            }
            _ => (t("home.header.notAnswering"), Tone::Crit),
        }
    }
}
