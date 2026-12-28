//! The install's shared state and its broadcast channel. What it holds and
//! how it changes is losos-installer-core's [`Board`].

mod watch;

pub use losos_installer_core::watch::{
    Board, InstallStatus, LogEntry, StepStatus, WatchEvent, WatchSnapshot, WatchStep,
};
pub use watch::WatchState;
