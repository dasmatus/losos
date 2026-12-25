//! What `serve` is told about T3 Code.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use miette::{miette, Result};

/// `--t3code-socket PATH --t3code-boxes ID,ID [--t3code-port-range A-B]
/// [--t3code-status-file PATH]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct T3Opts {
    socket: PathBuf,
    boxes: Vec<String>,
    ports: (u16, u16),
    status_file: Option<PathBuf>,
}

impl T3Opts {
    /// # Errors
    /// No box, a box twice, an id no box can have, or too few ports.
    pub fn new(
        socket: PathBuf,
        boxes: Vec<String>,
        ports: (u16, u16),
        status_file: Option<PathBuf>,
    ) -> Result<Self> {
        if boxes.is_empty() {
            return Err(miette!("T3 Code needs at least one box to run agents on"));
        }
        let bad = |id: &&String| id.is_empty() || id.contains([':', '/']) || id.contains(' ');
        if let Some(id) = boxes.iter().find(bad) {
            return Err(miette!("{id:?} is no box id"));
        }
        if boxes.iter().collect::<BTreeSet<_>>().len() < boxes.len() {
            return Err(miette!("a box is listed twice for T3 Code"));
        }
        let room = usize::from(ports.1.saturating_sub(ports.0)) + 1;
        if boxes.len() > room {
            let count = boxes.len();
            return Err(miette!("{count} T3 Code boxes and only {room} ports"));
        }
        Ok(Self {
            socket,
            boxes,
            ports,
            status_file,
        })
    }

    /// Where the shims connect.
    #[must_use]
    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// The boxes that may run agents, in the operator's order.
    #[must_use]
    pub fn boxes(&self) -> &[String] {
        &self.boxes
    }

    /// The edge's loopback ports, the first box at the first one.
    #[must_use]
    pub fn ports(&self) -> (u16, u16) {
        self.ports
    }

    /// Where the edge module keeps T3's state and sign-in code.
    #[must_use]
    pub fn status_file(&self) -> Option<&Path> {
        self.status_file.as_deref()
    }
}
