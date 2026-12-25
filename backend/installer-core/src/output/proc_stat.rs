//! The processor's and the processes' numbers under `/proc`.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// Reads `/proc/stat` and `/proc/<pid>/stat`.
pub struct ProcStat;

impl ProcStat {
    /// `/proc/stat`'s first line: the time spent busy and in all.
    #[must_use]
    pub fn cpu_times(stat: &str) -> Option<(u64, u64)> {
        let line = stat.lines().find(|line| line.starts_with("cpu "))?;
        let times: Vec<u64> = line
            .split_whitespace()
            .skip(1)
            .filter_map(|word| word.parse().ok())
            .collect();
        let total: u64 = times.iter().take(8).sum();
        // idle and iowait are the time the processor waited.
        let idle: u64 = times.iter().skip(3).take(2).sum();
        Some((total.saturating_sub(idle), total))
    }

    /// One process in `/proc/<pid>/stat`: its name, its processor time in
    /// ticks and its resident memory in pages.
    #[must_use]
    pub fn process(stat: &str) -> Option<(String, u64, u64)> {
        let open = stat.find('(')?;
        let close = stat.rfind(')')?;
        let name = stat.get(open + 1..close)?.to_owned();
        // After the name: state is field 3, utime 14, stime 15, rss 24.
        let rest: Vec<&str> = stat.get(close + 2..)?.split_whitespace().collect();
        let field = |number: usize| {
            rest.get(number - 3)
                .and_then(|word| word.parse::<u64>().ok())
        };
        Some((name, field(14)? + field(15)?, field(24)?))
    }
}

#[cfg(test)]
mod tests;
