//! Asking the box for this computer's credential, as the person `losos
//! login` signed in: `POST /api/devices/backups` with `only`. The session
//! is the proof, so no password is asked here; `LosOS` Login asked for it,
//! the second factor and consent at sign-in.

use serde_json::{json, Value};

use super::Service;
use crate::envelope::Transport;
use crate::problem::{Problem, Result};
use crate::tr;

impl Service {
    /// The credential's key in the box's answer, and what `only` names.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Service::Cloud => "cloud",
            Service::Repos => "repos",
        }
    }

    /// The box's credential for `device`: `{user, appPassword, path}` for
    /// `LosOS` Cloud, `{user, token, path}` for `LosOS` Repos.
    pub(crate) fn mint(self, transport: &dyn Transport, device: &str) -> Result<Value> {
        let answer = transport.request(
            "POST",
            "/api/devices/backups",
            json!({ "device": device, "only": self.key() }),
        )?;
        if answer.status == 404 {
            return Err(Problem::new("losos::box", tr!("tui.computer.tooOld")));
        }
        let answer = answer.into_result()?;
        if self == Service::Repos && answer.get("reposOff") == Some(&json!(true)) {
            return Err(Problem::new("losos::git", tr!("tui.computer.gitOff")));
        }
        match answer.get(self.key()) {
            Some(credential) if credential.is_object() => Ok(credential.clone()),
            _ => {
                let why: Vec<&str> = answer
                    .get("problems")
                    .and_then(Value::as_array)
                    .map(|problems| problems.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();
                Err(Problem::new(
                    "losos::box",
                    if why.is_empty() {
                        tr!("tui.computer.oddAnswer")
                    } else {
                        why.join(" ")
                    },
                ))
            }
        }
    }
}
