//! What the edge's module tells the shim.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::Context as _;
use losos_t3_core::Agent;
use serde::Deserialize;

/// `/etc/losos/t3code.json`, or the file `LOSOS_T3_CONFIG` names. Without
/// one the usual values hold.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Config {
    /// The socket of the edge's door.
    door: PathBuf,
    /// The answer to `--version`, by the agent's program.
    versions: BTreeMap<String, String>,
    /// More folders below the home folder that every agent may need, such as
    /// the one T3 Code keeps attachments in.
    folders: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            door: "/run/losos-t3code/door.sock".into(),
            versions: BTreeMap::new(),
            folders: Vec::new(),
        }
    }
}

impl Config {
    pub(crate) fn read() -> anyhow::Result<Self> {
        let path = std::env::var_os("LOSOS_T3_CONFIG")
            .map_or_else(|| "/etc/losos/t3code.json".into(), PathBuf::from);
        let text = match std::fs::read(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            text => text.with_context(|| format!("reading {}", path.display()))?,
        };
        serde_json::from_slice(&text).with_context(|| format!("reading {}", path.display()))
    }

    pub(crate) fn door(&self) -> &Path {
        &self.door
    }

    /// The version LosOS ships, for agents it ships.
    pub(crate) fn version(&self, agent: Agent) -> Option<&str> {
        self.versions.get(agent.program()).map(String::as_str)
    }

    pub(crate) fn folders(&self) -> &[String] {
        &self.folders
    }
}
