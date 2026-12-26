//! One virtual machine as a container, as data. [`Spec`] is what the edge
//! asks for and [`Paths`] where its files are; the plans make the command
//! lines of the image's programs and read what they answer. Nothing here
//! does I/O: `losos-machine` (`backend/machine`) does.
#![no_std]

extern crate alloc;

mod disk;
mod fetch;
mod paths;
mod program;
mod qemu;
mod qmp;
mod room;
mod seed;
mod spec;
mod tries;
mod unpack;

pub use disk::DiskPlan;
pub use fetch::FetchPlan;
pub use paths::Paths;
pub use program::{Program, User};
pub use qemu::{Engine, Qemu};
pub use qmp::{Ask, Awaited};
pub use room::Room;
pub use seed::SeedPlan;
pub use spec::{Source, Spec};
pub use tries::Count;
pub use unpack::Packing;
