//! What a browser watching the install is told: the state, how it changes,
//! the progress git and nix print, and where and how the page is served. The
//! lock, the clock, the file reads and the HTTP server are the backend's (`backend/src/install_watch`).

mod address;
mod ansi;
mod asset;
mod board;
mod clock;
mod frame;
mod log_follow;
pub mod measure;
mod snapshot;

pub use address::Address;
pub use ansi::Ansi;
pub use asset::Asset;
pub use board::Board;
pub use frame::Frame;
pub use log_follow::{LogFollow, LogNews};
pub use measure::Measure;
pub use snapshot::{InstallStatus, LogEntry, StepStatus, WatchEvent, WatchSnapshot, WatchStep};
