//! The rules of repairing a service with OpenCode, with no I/O.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod answer;
mod asking;
mod attempt;
mod book;
mod change;
mod compose_env;
mod edit;
mod edits;
mod edits_file;
mod edits_words;
mod events;
mod guard;
mod guard_words;
mod hands;
mod image;
mod kept;
mod kind;
mod known_word;
mod log_lines;
mod model;
mod outside;
mod probe;
mod project;
mod prompt;
mod proposal;
mod registry;
mod repair;
mod rests;
mod safe_value;
mod secret;
mod service;
mod setting;
mod shown;
mod swaps;
mod veil;

pub use answer::Answer;
pub use attempt::Attempt;
pub use book::{Book, Pause};
pub use change::{Change, Target};
pub use edit::{Edit, Step};
pub use events::{Events, Heard};
pub use hands::{Fault, Hands};
pub use image::{Image, Images};
pub use kept::Kept;
pub use kind::Kind;
pub use log_lines::LogLines;
pub use model::Model;
pub use probe::{Ask, Probe, Reply};
pub use project::ProjectFile;
pub use prompt::Prompt;
pub use proposal::{Proposal, Refused};
pub use registry::Registry;
pub use repair::Repair;
pub use rests::Rests;
pub use service::Service;
pub use shown::Shown;
pub use veil::Veil;

#[cfg(test)]
mod tests;
