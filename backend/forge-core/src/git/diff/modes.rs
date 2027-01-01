//! A file whose mode changed: git keeps one bit of it, whether the file may
//! be run.

/// What became of the right to run a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModeChange {
    /// It may be run now (`100644` to `100755`).
    Executable,
    /// It may not any more.
    NotExecutable,
}

impl ModeChange {
    /// Read from what git prints between a file's names and its first hunk.
    pub(super) fn parse(header: &str) -> Option<ModeChange> {
        let mode = |name: &str| header.lines().find_map(|line| line.strip_prefix(name));
        match (mode("old mode ")?, mode("new mode ")?) {
            (old, new) if old == new => None,
            (_, "100755") => Some(ModeChange::Executable),
            _ => Some(ModeChange::NotExecutable),
        }
    }
}
