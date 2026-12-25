//! Reading the table of processes.

use std::fs;

/// The processes of this machine, as `/proc` tells them.
pub(crate) struct Processes;

impl Processes {
    /// The process that started this one, or took it over.
    pub(crate) fn parent(process: u32) -> Option<u32> {
        let stat = fs::read_to_string(format!("/proc/{process}/stat")).ok()?;
        // The name in brackets may hold anything, brackets too.
        let (_, rest) = stat.rsplit_once(") ")?;
        rest.split(' ').nth(1)?.parse().ok()
    }

    /// Every process whose parent this one is.
    pub(crate) fn children(parent: u32) -> Vec<u32> {
        fs::read_dir("/proc")
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
            .filter(|process| Self::parent(*process) == Some(parent))
            .collect()
    }
}
