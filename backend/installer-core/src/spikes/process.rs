//! The processes at a spike's peak.

use super::Resource;
use crate::output::ProcStat;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Reverse;

/// One process as `/proc/<pid>/stat` shows it now.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(pid, ticks), build)]
pub struct Seen {
    pid: u32,
    name: String,
    /// Processor time since it started, in ticks.
    ticks: u64,
    /// Resident memory, in pages.
    pages: u64,
}

impl Seen {
    /// The process `pid` from the text of its `stat` file.
    #[must_use]
    pub fn from_stat(pid: u32, stat: &str) -> Option<Self> {
        let (name, ticks, pages) = ProcStat::process(stat)?;
        Some(Self {
            pid,
            name,
            ticks,
            pages,
        })
    }
}

/// One process at the spike's peak.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Process {
    name: String,
    /// Resident memory, in MiB.
    rss_mib: u64,
    /// Share of one core over the last second, in percent.
    cpu_percent: u64,
}

impl Process {
    /// The eight biggest processes by memory or processor, the biggest
    /// first. `before` is each one's ticks a second ago.
    #[must_use]
    pub fn top(now: &[Seen], before: &BTreeMap<u32, u64>, by: Resource) -> Vec<Self> {
        // USER_HZ is 100 and pages are 4 KiB on every x86_64 Linux.
        let mut list: Vec<Self> = now
            .iter()
            .map(|seen| Self {
                name: seen.name.clone(),
                rss_mib: seen.pages * 4 / 1024,
                cpu_percent: seen
                    .ticks
                    .saturating_sub(before.get(&seen.pid).copied().unwrap_or(seen.ticks)),
            })
            .collect();
        match by {
            Resource::Memory => list.sort_by_key(|process| Reverse(process.rss_mib)),
            Resource::Processor => list.sort_by_key(|process| Reverse(process.cpu_percent)),
        }
        list.truncate(8);
        list
    }
}

#[cfg(test)]
mod tests;
