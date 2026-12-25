//! Build with AI: a language model on this box writes a widget or an app
//! from the owner's description.
//!
//! Everything here is a rule over values. `backend/src/builder.rs` runs the
//! `curl`, the thread, the lock and the clock, and calls it.

// The result of a build is text and nothing more: it lands in the same
// editor and the same frame as code typed by hand, with no privilege typed
// code lacks, and nothing is saved until the owner saves it.
//
// A small model gets the shape of an answer right far more often than the
// details, so a build is a loop of steps the page shows as they happen:
// write, check, try, fix, until nothing is found wrong or the fixes run out.
// The box drives the loop and the model only writes and fixes, in a fenced
// shape. A model the size of the default one does not call tools: given
// Ollama's tool calls it answered with none in six turns out of six, so it
// is never asked to pick its next step. Each fix is one more turn with the
// last answer and what was found wrong with it, and the best answer of the
// build is kept.
//
// An app that passes the check is tried in the owner's browser: no app code
// runs on the box, so the build hands the page the compiled app (`Trial`),
// the page fills every field, presses the first button and reports what it
// showed, kept and threw (`TryReport`). With no page open, the build carries
// on untried.

mod answer;
mod attempt;
mod best;
mod blocks;
mod build;
mod builds;
mod chat;
mod config;
mod example;
mod keep;
mod kind;
mod label;
mod limit;
mod message;
mod note;
mod problems;
mod refused;
mod report;
mod request;
mod step;
mod stream;
mod summary;
mod widget;

#[cfg(test)]
mod tests;

pub use answer::Answer;
pub use attempt::{Attempt, Compiled, Work};
pub use best::{Best, Kept};
pub use build::{Build, Fault, Status};
pub use builds::{Builds, Ending};
pub use chat::Repair;
pub use config::{Config, Ready, Settings};
pub use kind::Kind;
pub use limit::Limit;
pub use problems::Mistakes;
pub use refused::Refused;
pub use report::TryReport;
pub use request::Request;
pub use step::{Step, StepKind, Trial};
pub use stream::{Heard, Reading, Streamed, Tokens};
pub use summary::Summary;
