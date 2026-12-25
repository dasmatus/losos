//! What a browser watching the install is told: the state, how it changes,
//! and the progress git and nix print. The lock, the clock and the HTTP
//! server are the backend's (`backend/src/install_watch`).

mod ansi;
mod board;
mod clock;
pub mod measure;
mod snapshot;

pub use ansi::Ansi;
pub use board::Board;
pub use measure::Measure;
pub use snapshot::{InstallStatus, LogEntry, StepStatus, WatchEvent, WatchSnapshot, WatchStep};
