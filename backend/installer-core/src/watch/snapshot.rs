//! What a browser is told about the install.

use super::Measure;
use alloc::string::String;
use alloc::vec::Vec;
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

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(status, elapsed_secs), set(status, elapsed_secs), build)]
#[serde(rename_all = "camelCase")]
pub struct WatchStep {
    id: String,
    todo: String,
    doing: String,
    status: StepStatus,
    /// Seconds it took, or has taken so far; none before it starts.
    elapsed_secs: Option<u64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(seq, line), build)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    seq: u64,
    elapsed_secs: u64,
    line: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(status, steps, elapsed_secs, error, rebooting, logs),
    copy(measure),
    take(steps, logs),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct WatchSnapshot {
    status: InstallStatus,
    steps: Vec<WatchStep>,
    current_step: usize,
    /// How far the running step has come, when its command says.
    measure: Option<Measure>,
    drives: Vec<String>,
    tpm: bool,
    host_name: String,
    activity: Option<String>,
    network_wait_secs: Option<u64>,
    elapsed_secs: u64,
    error: Option<String>,
    rebooting: bool,
    addresses: Vec<String>,
    logs: Vec<LogEntry>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", content = "data", rename_all = "lowercase")]
pub enum WatchEvent {
    Status(WatchSnapshot),
    Log(LogEntry),
    Measure(Measure),
}
