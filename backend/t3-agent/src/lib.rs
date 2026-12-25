//! T3 Code's agents away from T3 Code: [`Shim`] is what T3 starts on the
//! edge, [`Worker`] runs the real agent in a machine on a box. The agent's
//! words and the files it changed travel in one stream in the order they
//! happened, which is why T3 never hears of a file before it has it.

mod files;
mod home;
mod processes;
mod shim;
mod wire;
mod worker;

pub use shim::Shim;
pub use worker::Worker;
