//! How long a box waits before it gives a stopped Swarm its key again. Both
//! the lock's thread and the hivemind's unlock docker-mesh, so the tries are
//! counted in a file on `/run`; its age is the time since the last one.

use std::path::PathBuf;
use std::time::Duration;

/// The count of restarts that did not help, one after another.
pub struct Retry {
    file: PathBuf,
}

impl Retry {
    /// The count kept in `file`.
    #[must_use]
    pub fn at(file: PathBuf) -> Self {
        Self { file }
    }

    /// The box's own, gone after a reboot.
    #[must_use]
    pub fn of_mesh() -> Self {
        Self::at(PathBuf::from("/run/losos/swarm-retries"))
    }

    /// The wait after `tries` restarts: none after the first, then half a
    /// minute, doubling up to ten minutes.
    #[must_use]
    pub fn wait(tries: u32) -> Duration {
        let doubled = match tries.checked_sub(2) {
            None => 0,
            Some(more) => 30 << more.min(5),
        };
        Duration::from_secs(doubled.min(600))
    }

    /// Whether the wait after the last restart is over.
    #[must_use]
    pub fn is_due(&self) -> bool {
        self.age().is_none_or(|age| age >= Self::wait(self.tries()))
    }

    /// Count one more restart. A box that needed `/run/losos` for nothing
    /// yet does not have it.
    ///
    /// # Errors
    /// The file cannot be written.
    pub fn count(&self) -> std::io::Result<()> {
        if let Some(dir) = self.file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&self.file, (self.tries().saturating_add(1)).to_string())
    }

    /// The Swarm runs: the next trouble starts from nothing.
    pub fn clear(&self) {
        // Most often there is no file.
        let _ = std::fs::remove_file(&self.file);
    }

    fn tries(&self) -> u32 {
        let text = std::fs::read_to_string(&self.file).unwrap_or_default();
        text.trim().parse().unwrap_or_default()
    }

    /// None without a file, or with one from the future (the clock was set).
    fn age(&self) -> Option<Duration> {
        let written = std::fs::metadata(&self.file).ok()?.modified().ok()?;
        written.elapsed().ok()
    }
}
