//! T3 Code runs on the edge, and its agents run in machines on the boxes.
//! This is what the two ends agree on: the [`Frame`]s of a session, the
//! [`Secret`] both prove, the [`Choice`] of a box, and the rules that keep
//! the project's files in step. Nothing here does I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod agent;
mod broken;
mod choice;
mod content;
mod door;
mod env;
mod env_answer;
mod environment;
mod file_frames;
mod folders;
mod frame;
mod git_index;
mod have;
mod head;
mod limit;
mod manifest;
mod order;
mod pack;
mod path;
mod port_scan;
mod proof;
mod root;
mod roots;
mod settle;
mod start;
mod stream;
#[cfg(test)]
mod tests;

pub use agent::Agent;
pub use broken::Broken;
pub use choice::{Candidate, Choice};
pub use content::{Content, Reading};
pub use door::{Answer, Ask};
pub use env::{EnvAsk, EnvLimit};
pub use env_answer::{DirEntry, EnvAnswer};
pub use environment::Environment;
pub use file_frames::{Gone, Piece, Put};
pub use folders::FolderScan;
pub use frame::{Exit, Frame};
pub use git_index::GitIndex;
pub use have::Have;
pub use head::Head;
pub use limit::{Limit, Wait};
pub use manifest::{Compared, Kind, Manifest, Stamp};
pub use order::Order;
pub use path::FilePath;
pub use port_scan::PortScan;
pub use proof::{DoorSide, Secret, WorkerSide};
pub use root::{Root, Sort};
pub use roots::{Located, Roots};
pub use settle::{Side, Verdict};
pub use start::Start;
pub use stream::Stream;
