//! The plugin's thinking, apart from the box: what a journal entry says went
//! wrong, how a scan's findings join the problems already kept, and what the
//! page is shown. Everything here runs in `cargo test` on fixtures.

mod kernel;
mod state;
mod stopped;

use alloc::{borrow::ToOwned, string::String, vec::Vec};
use kernel::Kernel;
use losos_report::known;
use losos_report::problem::{crash_signal, Kind, Problem};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
pub use state::State;
pub use stopped::Stopped;

/// systemd's message for a unit's process that exited other than cleanly
/// (`SD_MESSAGE_UNIT_PROCESS_EXIT`): fields `EXIT_CODE`, `EXIT_STATUS`.
pub const PROCESS_EXIT: &str = "98e322203f7a4ed290d09fe03c09fe15";
/// systemd's message for a unit that ended in a failed result
/// (`SD_MESSAGE_UNIT_FAILURE_RESULT`): field `UNIT_RESULT`.
pub const FAILURE_RESULT: &str = "d9b373ed55a64feb8242e02dbe79a49c";

/// How many problems the file keeps; the ones seen longest ago go first.
pub const KEEP: usize = 200;

/// One thing a scan found, with when.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Event {
    problem: Problem,
    /// Seconds since the epoch.
    at: u64,
    /// The run of the unit it happened in.
    invocation: Option<String>,
}

/// A journal entry's field as text; the journal writes binary fields as
/// arrays of bytes.
fn field(entry: &Value, name: &str) -> Option<String> {
    match &entry[name] {
        Value::String(s) => Some(s.clone()),
        Value::Array(bytes) => {
            let bytes: Option<Vec<u8>> = bytes
                .iter()
                .map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                .collect();
            bytes.map(|b| String::from_utf8_lossy(&b).into_owned())
        }
        _ => None,
    }
}

/// `__REALTIME_TIMESTAMP`, microseconds, as seconds.
fn when(entry: &Value) -> u64 {
    field(entry, "__REALTIME_TIMESTAMP")
        .and_then(|t| t.parse::<u64>().ok())
        .map_or(0, |us| us / 1_000_000)
}

/// The unit a systemd message is about: a system unit, or a person's own.
fn unit_of(entry: &Value) -> Option<String> {
    field(entry, "UNIT").or_else(|| field(entry, "USER_UNIT"))
}

/// `name[123]: segfault at …` and `name[123] general protection …` → `name`.
fn bracketed_name(message: &str) -> Option<String> {
    let open = message.find('[')?;
    let name = message[..open].trim().rsplit(' ').next()?.trim();
    let pid = message[open + 1..].split(']').next()?;
    (!name.is_empty() && !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit()))
        .then(|| name.to_owned())
}

/// What one journal entry says went wrong, if anything.
#[must_use]
pub fn event_of(entry: &Value) -> Option<Event> {
    let at = when(entry);
    let message = field(entry, "MESSAGE").unwrap_or_default();
    let id = field(entry, "MESSAGE_ID");
    let problem = match id.as_deref() {
        Some(PROCESS_EXIT) => {
            let code = field(entry, "EXIT_CODE").unwrap_or_default();
            let signal = crash_signal(&field(entry, "EXIT_STATUS").unwrap_or_default())?;
            if code != "dumped" && code != "killed" {
                return None;
            }
            Problem::build()
                .kind(Kind::Crashed)
                .unit(unit_of(entry))
                .process(None)
                .signal(Some(signal.to_owned()))
                .result(None)
                .done()
        }
        Some(FAILURE_RESULT) => {
            let result = field(entry, "UNIT_RESULT")
                .or_else(|| {
                    // "Failed with result 'exit-code'."
                    let rest = message.split("result '").nth(1)?;
                    Some(rest.split('\'').next()?.to_owned())
                })
                .unwrap_or_else(|| "failed".to_owned());
            if result == "success" {
                return None;
            }
            Problem::build()
                .kind(Kind::Failed)
                .unit(unit_of(entry))
                .process(None)
                .signal(None)
                .result(Some(result))
                .done()
        }
        _ if field(entry, "_TRANSPORT").as_deref() == Some("kernel") => {
            Kernel::kernel_event(&message)?
        }
        _ => return None,
    };
    Some(Event::new(problem, at, field(entry, "INVOCATION_ID")))
}

/// A problem as the file keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(first, last, count, documented, stopped),
    set(dismissed_at_count, documented, sent)
)]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    /// The fingerprint.
    id: String,
    kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    process: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    signal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    result: Option<String>,
    first: u64,
    last: u64,
    count: u64,
    /// The count when the owner dismissed it: it comes back once it
    /// happens again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dismissed_at_count: Option<u64>,
    /// The known.json entry that explains it, decided when it was first
    /// seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    documented: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sent: Option<Sent>,
    /// The last rebuild that failed because of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stopped: Option<Stopped>,
}

/// Where a report of it went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(build)]
#[serde(rename_all = "camelCase")]
pub struct Sent {
    url: String,
    existing: bool,
    at: u64,
}

impl Kept {
    #[must_use]
    pub fn problem(&self) -> Problem {
        Problem::build()
            .kind(Kind::parse(&self.kind).unwrap_or(Kind::Failed))
            .unit(self.unit.clone())
            .process(self.process.clone())
            .signal(self.signal.clone())
            .result(self.result.clone())
            .done()
    }

    #[must_use]
    pub fn dismissed(&self) -> bool {
        self.dismissed_at_count == Some(self.count)
    }
}

/// One problem as the page reads it.
#[must_use]
pub fn view(kept: &Kept) -> Value {
    let problem = kept.problem();
    let documented = kept.documented.as_deref().and_then(|id| {
        known::all()
            .into_iter()
            .find(|(k, _)| *k.id() == id)
            .map(|(k, _)| {
                json!({
                    "id": k.id(),
                    "page": k.page(),
                    "title": { "en": k.title()[0], "sk": k.title()[1], "de": k.title()[2] },
                })
            })
    });
    json!({
        "id": kept.id,
        "kind": kept.kind,
        "unit": kept.unit,
        "process": kept.process,
        "signal": kept.signal,
        "result": kept.result,
        "title": problem.title(),
        "first": kept.first,
        "last": kept.last,
        "count": kept.count,
        "dismissed": kept.dismissed(),
        "documented": documented,
        "sent": kept.sent,
    })
}

/// `GET /api/problems`: the newest first, the dismissed ones last.
#[must_use]
pub fn list(state: &State, repository: Option<&str>) -> Value {
    let mut problems: Vec<&Kept> = state.problems().iter().collect();
    problems.sort_by_key(|p| (p.dismissed(), core::cmp::Reverse(p.last)));
    json!({
        "reporting": repository.map(|r| json!({ "repository": r })),
        "problems": problems.into_iter().map(view).collect::<Vec<_>>(),
    })
}

/// The names in `GET /api/people`'s answer that a report must not carry:
/// sign-in names, display names and e-mail addresses.
#[must_use]
pub fn people_names(people: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for p in people["people"].as_array().into_iter().flatten() {
        for key in ["name", "displayName", "displayname", "email"] {
            if let Some(s) = p[key].as_str() {
                out.push(s.to_owned());
                // A display name's words each name the person too.
                if key != "email" {
                    out.extend(s.split_whitespace().map(str::to_owned));
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests;
