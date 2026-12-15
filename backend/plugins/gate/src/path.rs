//! The files lososd keeps on `/run` and the keys the gate reads in them.

/// The files lososd keeps on `/run`; a plugin lists [`RunFile::Dir`] read-only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RunFile {
    /// The edge path, in systemd `EnvironmentFile=` syntax.
    EdgePath,
    /// Present while lososd found no edge to dial.
    NoEdge,
    /// The directory holding both.
    Dir,
}

impl RunFile {
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::EdgePath => "/run/losos/edge-path.env",
            Self::NoEdge => "/run/losos/edge-none",
            Self::Dir => "/run/losos",
        }
    }
}

/// The keys of the edge path file the gate reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum PathKey {
    Url,
    Tier,
    Source,
}

impl PathKey {
    fn name(self) -> &'static str {
        match self {
            Self::Url => "LOSOS_EDGE_PATH_URL",
            Self::Tier => "LOSOS_EDGE_PATH_TIER",
            Self::Source => "LOSOS_EDGE_PATH_SOURCE",
        }
    }

    /// This key's value in the file's text, unquoted.
    pub(crate) fn value_in(self, text: &str) -> Option<&str> {
        text.lines()
            .filter_map(|line| line.split_once('='))
            .find(|(key, _)| key.trim() == self.name())
            .map(|(_, value)| value.trim().trim_matches('"'))
    }
}
