//! The settings the panes change, written the way the script pages write
//! them (lib/api.ts's buildOverridesNix): the whole of overrides.nix, the
//! eleven lines every apply carries and then every other line the box has,
//! sent to `POST /api/apply`, which starts a rebuild. A pane's form sends
//! only its own fields, each with the value it showed, so a field nobody
//! touched keeps whatever the box has now.

use crate::host::Host;
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
pub use nix::NixText;
use serde_json::Value;

mod mine;
mod nix;
pub use mine::Mine;

/// The eleven lines: the name in overrides.nix, the key in
/// `GET /api/settings`, and whether it is a string.
pub const OWNED: &[(&str, &str, bool)] = &[
    ("sharingMyStorage", "sharingMyStorage", false),
    ("hostName", "hostName", true),
    ("gpu.enable", "gpuEnable", false),
    ("edgeGateway.tunnel.enable", "proxyEnable", false),
    ("cluster.enable", "clusterEnable", false),
    ("cluster.shareCompute", "shareCompute", false),
    ("cluster.computeWindow.start", "computeWindowStart", true),
    ("cluster.computeWindow.end", "computeWindowEnd", true),
    ("hardening.malloc", "hardeningMalloc", false),
    ("hardening.nosmt", "hardeningNosmt", false),
    ("hardening.usbguard", "hardeningUsbguard", false),
];

/// lib/api.ts's `HOSTNAME_PATTERN`.
#[must_use]
pub fn host_name_ok(name: &str) -> bool {
    let b = name.as_bytes();
    !b.is_empty()
        && b.len() <= 63
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'-')
        && b[0] != b'-'
        && b[b.len() - 1] != b'-'
}

/// What one field of a pane's form says: the setting's key, the value the
/// page showed and the one sent.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Change {
    key: &'static str,
    value: Value,
}

/// The fields of `form` that differ from what the page showed (`was.<key>`),
/// for the `keys` a pane draws. A switch left off is absent from a form,
/// so a key with a `was` and no value is a switch turned off.
#[must_use]
pub fn changes(
    form: &[(String, String)],
    switches: &[&'static str],
    texts: &[&'static str],
) -> Vec<Change> {
    let field = |name: &str| crate::web::field(form, name);
    let mut out = Vec::new();
    for key in switches {
        let Some(was) = field(&format!("was.{key}")) else {
            continue;
        };
        let now = field(key) == Some("on");
        if now != (was == "on") {
            out.push(Change {
                key,
                value: Value::Bool(now),
            });
        }
    }
    for key in texts {
        let (Some(was), Some(now)) = (field(&format!("was.{key}")), field(key)) else {
            continue;
        };
        let now = now.trim();
        if now != was {
            out.push(Change {
                key,
                value: Value::String(now.to_string()),
            });
        }
    }
    out
}

/// Why an apply did not start, in the box's words when it gave any.
#[derive(losos_fields::Fields)]
#[fields(names(reason), take(reason))]
pub struct NotStarted(Option<String>);

/// Write the changes over what the box has now and start the rebuild;
/// the rebuild's job when it started.
/// # Errors
/// [`NotStarted`], with the box's words when it gave any.
pub fn apply(host: &mut dyn Host, changes: &[Change]) -> Result<String, NotStarted> {
    let mut settings = host.get("/api/settings").ok_or(NotStarted(None))?;
    for c in changes {
        settings[c.key] = c.value.clone();
    }
    let extras = host
        .get("/api/options")
        .map_or_default(|o| NixText::extras_of(&o));
    let body = NixText::overrides_nix(&settings, &extras);
    let answer = host.call("POST", "/api/apply", Some("text/plain"), body.as_bytes());
    if answer.ok() {
        Ok(answer.json()["job"]
            .as_str()
            .unwrap_or_default()
            .to_string())
    } else {
        Err(NotStarted(
            answer.json()["error"].as_str().map(str::to_string),
        ))
    }
}

/// `GET /api/status`, as the panes read it.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(state, message), edit(state))]
pub struct Status {
    state: losos_states::State,
    message: String,
    job: Option<String>,
}

impl Status {
    #[must_use]
    pub fn from_json(v: &Value) -> Status {
        Status {
            state: losos_states::State::read(v["state"].as_str().unwrap_or("idle")),
            message: v["message"].as_str().unwrap_or_default().to_string(),
            job: v["job"]
                .as_str()
                .filter(|j| !j.is_empty())
                .map(str::to_string),
        }
    }

    #[must_use]
    pub fn building(&self) -> bool {
        self.state == losos_states::State::Building
    }
}

/// How long a started rebuild may go unreported before the page stops
/// waiting for it (use-settings-form.ts's `SETTLE_MS`, a little longer: this
/// page asks less often).
pub const SETTLE_SECS: u64 = 30;

/// Where this browser's rebuild stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Watch {
    /// Nothing to show.
    Idle,
    /// A rebuild runs: this browser's own, or one it joined.
    Building { ours: bool, message: String },
    /// Asked for, and not reported yet.
    Starting,
    /// Ours ended: done or failed, with the box's last line.
    Ended { done: bool, message: String },
}

#[must_use]
pub fn watch(status: &Status, mine: Option<&Mine>, now: u64) -> Watch {
    let ours = |s: &Status| mine.is_some_and(|m| s.job.as_deref() == Some(m.job().as_str()));
    if status.building() {
        return Watch::Building {
            ours: ours(status),
            message: status.message.clone(),
        };
    }
    let Some(m) = mine else { return Watch::Idle };
    if ours(status) && status.state.is_over() {
        return Watch::Ended {
            done: status.state == losos_states::State::Done,
            message: status.message.clone(),
        };
    }
    if now.saturating_sub(m.since()) < SETTLE_SECS {
        Watch::Starting
    } else {
        Watch::Idle
    }
}

#[cfg(test)]
mod tests;
