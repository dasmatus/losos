//! What a LosOS box remembers and how that may change: its state and
//! settings, storage, backups, recovery code and configuration repository.
//!
//! Nothing here does I/O. File text, the time and random bytes come in as
//! arguments; lososd reads, runs and writes.
#![no_std]

extern crate alloc;

pub mod add_disk;
pub mod autoprovision;
pub mod backup;
pub mod box_id;
pub mod config_repo;
pub mod erase;
pub mod host_name;
pub mod model;
pub mod options;
pub mod overrides;
pub mod percent;
pub mod rebuild;
pub mod recovery;
pub mod unlock_server;
