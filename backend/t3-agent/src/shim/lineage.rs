//! Which loopback ports belong to T3 Code.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;

use crate::processes::Processes;

/// The processes that started this one. T3 Code is among them, and only a
/// port that one of them listens on is carried to an agent: an address in
/// the text of a question opens nothing else on the edge.
pub(crate) struct Lineage(Vec<u32>);

impl Lineage {
    /// Look up from this process to the first of all.
    pub(crate) fn find() -> Self {
        let mut found = Vec::new();
        let mut process = std::os::unix::process::parent_id();
        while process > 0 && !found.contains(&process) {
            found.push(process);
            process = Processes::parent(process).unwrap_or(0);
        }
        Self(found)
    }

    /// Whether one of them listens on this port.
    pub(crate) fn listens(&self, port: u16) -> bool {
        let sockets = Self::sockets(port);
        !sockets.is_empty()
            && self.0.iter().any(|process| {
                fs::read_dir(format!("/proc/{process}/fd"))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter_map(|entry| fs::read_link(entry.path()).ok())
                    .any(|link| sockets.contains(link.as_os_str()))
            })
    }

    /// The sockets that listen on a port, as `/proc` names them.
    fn sockets(port: u16) -> BTreeSet<OsString> {
        ["/proc/net/tcp", "/proc/net/tcp6"]
            .iter()
            .filter_map(|table| fs::read_to_string(table).ok())
            .flat_map(|table| Self::listening(&table, port))
            .map(|inode| format!("socket:[{inode}]").into())
            .collect()
    }

    fn listening(table: &str, port: u16) -> Vec<String> {
        let ending = format!(":{port:04X}");
        table
            .lines()
            .filter_map(|line| {
                let mut words = line.split_ascii_whitespace();
                let own = words.nth(1)?;
                let state = words.nth(1)?;
                // 0A is LISTEN.
                (own.ends_with(&ending) && state == "0A")
                    .then(|| words.nth(5).map(String::from))
                    .flatten()
            })
            .collect()
    }
}
