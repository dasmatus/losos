//! Whether a command starts on a cold page cache: read-ahead threads pay
//! for themselves only then, and cost a warm run its tail.

use super::Repo;
use crate::error::Result;
use speedrun_core::ObjectId;

/// Whether the page cache held the first file a command read.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CacheState {
    Warm,
    Cold,
}

/// A read slower than this many microseconds may have gone to the disk.
#[repr(u64)]
enum ColdRead {
    Micros = 150,
}

/// The kernel's count of bytes this process had fetched from storage.
pub(crate) trait StorageReads {
    /// `read_bytes` from `/proc/self/io`; `None` where that is unreadable.
    fn storage_read_bytes() -> Option<u64>;
}

impl StorageReads for CacheState {
    fn storage_read_bytes() -> Option<u64> {
        let text = std::fs::read_to_string("/proc/self/io").ok()?;
        let line = text.lines().find(|l| l.starts_with("read_bytes:"))?;
        line["read_bytes:".len()..].trim().parse().ok()
    }
}

impl Repo {
    /// The head, and whether reading it went to the disk: the rest of the
    /// repository is then most likely cold too. A slow read is confirmed by
    /// the kernel's storage count, so a warm run that was only preempted
    /// does not start read-ahead threads. `SPEEDRUN_CACHE=cold` forces the
    /// cold path, for tests.
    pub(crate) fn head_with_cache_state(&self) -> Result<(Option<ObjectId>, CacheState)> {
        let started = std::time::Instant::now();
        let head = self.head_id()?;
        let slow = started.elapsed() > std::time::Duration::from_micros(ColdRead::Micros as u64);
        let cold = (slow && CacheState::storage_read_bytes().is_none_or(|bytes| bytes > 0))
            || std::env::var_os("SPEEDRUN_CACHE").is_some_and(|v| v == "cold");
        Ok((
            head,
            if cold {
                CacheState::Cold
            } else {
                CacheState::Warm
            },
        ))
    }
}
