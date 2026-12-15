//! `speedrun check`: only the suites the changes need, in parallel, cached
//! in `.speedrun/cache/` by program, args, folder, tool version and the
//! blobs the job reads; cargo gets a lasting target dir and sccache. Files:
//! `signals`, `relevant` pick work; `probe`, `key` key it; `job` runs it;
//! `verify`, `results` keep the green ones; `run` ties them together.

mod job;
mod key;
mod probe;
mod relevant;
mod results;
mod run;
mod signals;
mod verify;

pub(crate) use key::*;
pub(crate) use probe::*;
pub(crate) use relevant::*;
