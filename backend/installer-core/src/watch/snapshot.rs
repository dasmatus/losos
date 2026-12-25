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
