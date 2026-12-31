//! How the box's one model (Qwen 3.5 0.8B on a small box) is asked for a
//! short answer, and when that answer is cut. Every ask reasons first
//! ([`Mode::Thinking`]); reasoning that loops or runs long is dropped and the
//! ask is made again without it ([`Mode::Plain`]). The answer stops at the
//! first sentence it repeats. The caller does the HTTP; this crate decides.
#![no_std]

extern crate alloc;

mod chunk;
mod repeats;
mod sampling;
mod steady;
mod turn;
pub mod writing;

pub use chunk::Chunk;
pub use repeats::Repeats;
pub use sampling::{Budget, Mode, Penalty};
pub use steady::Steady;
pub use turn::{Step, Turn};
pub use writing::Writing;
