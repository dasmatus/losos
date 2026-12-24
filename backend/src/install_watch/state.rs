//! The install's shared, serializable state and its broadcast channel.

mod clock;
mod inner;
mod watch;

pub use watch::WatchState;

use super::measure::Measure;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum InstallStatus {
    Running,
    Succeeded,
    Failed,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StepStatus {
    Pending,
    Active,
    Done,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WatchStep {
    pub id: String,
    pub todo: String,
    pub doing: String,
    pub status: StepStatus,
    /// Seconds it took, or has taken so far; none before it starts.
    pub elapsed_secs: Option<u64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub seq: u64,
    pub elapsed_secs: u64,
    pub line: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WatchSnapshot {
    pub status: InstallStatus,
    pub steps: Vec<WatchStep>,
    pub current_step: usize,
    /// How far the running step has come, when its command says.
    pub measure: Option<Measure>,
    pub drives: Vec<String>,
    pub tpm: bool,
    pub host_name: String,
    pub activity: Option<String>,
    pub network_wait_secs: Option<u64>,
    pub elapsed_secs: u64,
    pub error: Option<String>,
    pub rebooting: bool,
    pub addresses: Vec<String>,
    pub logs: Vec<LogEntry>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", content = "data", rename_all = "lowercase")]
pub enum WatchEvent {
    Status(WatchSnapshot),
    Log(LogEntry),
    Measure(Measure),
}

/// ANSI escape handling for log lines.
pub struct Ansi;

impl Ansi {
    /// Strip ANSI CSI/OSC escapes and carriage returns from a log line.
    #[must_use]
    pub fn strip_ansi(input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        let mut chars = input.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' {
                match chars.peek() {
                    Some('[') => {
                        chars.next();
                        for next in chars.by_ref() {
                            if ('\x40'..='\x7e').contains(&next) {
                                break;
                            }
                        }
                    }
                    Some(']') => {
                        chars.next();
                        while let Some(next) = chars.next() {
                            if next == '\x07' {
                                break;
                            }
                            if next == '\x1b' && chars.peek() == Some(&'\\') {
                                chars.next();
                                break;
                            }
                        }
                    }
                    _ => {}
                }
            } else if ch != '\r' {
                out.push(ch);
            }
        }
        out
    }
}
