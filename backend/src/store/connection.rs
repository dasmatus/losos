//! Where lososd reads the connection gate from on a box.

use std::path::PathBuf;

use losos_gate::{Gate, RunFile};

/// The two gate files, each at the path its unit variable names, else the
/// crate's default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GateFile {
    EdgePath,
    NoEdge,
}

impl GateFile {
    fn variable(self) -> &'static str {
        match self {
            Self::EdgePath => "LOSOS_EDGE_PATH_FILE",
            Self::NoEdge => "LOSOS_EDGE_NONE_FILE",
        }
    }

    fn default_file(self) -> RunFile {
        match self {
            Self::EdgePath => RunFile::EdgePath,
            Self::NoEdge => RunFile::NoEdge,
        }
    }

    /// Where this file is on this box.
    #[must_use]
    pub fn location(self) -> PathBuf {
        std::env::var_os(self.variable())
            .filter(|value| !value.is_empty())
            .map_or_else(|| PathBuf::from(self.default_file().path()), PathBuf::from)
    }

    /// The gate from the files lososd's `drive_edge_path` writes.
    #[must_use]
    pub fn read_gate() -> Gate {
        let text = std::fs::read_to_string(Self::EdgePath.location()).ok();
        Gate::decide(text.as_deref(), Self::NoEdge.location().exists())
    }
}
