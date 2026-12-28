//! What `losos-ci` remembers: runs, their jobs and the box's runner
//! setting, in one file of tables on Turso's engine (`losos-db`). A job's
//! log is a file beside it (`logs/<job>.log`), appended to as lines arrive.
//! One connection behind a mutex; how it is opened is in [`open`].

pub use losos_ci_core::record::{Job, NewJob, NewRun, Run};
use losos_db::Connection;
use std::sync::{Mutex, MutexGuard, PoisonError};

mod jobs;
mod open;
mod rows;
mod runs;
mod settings;

pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    /// Unix seconds.
    pub(crate) fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs().cast_signed())
    }

    fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests;
