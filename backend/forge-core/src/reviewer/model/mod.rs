//! The box's one model on its Ollama: where it is, what it is asked and
//! what its answer says. Asking it is the caller's.

mod config;
mod reply;

pub use config::{Config, Unset};
pub use reply::{Reply, ReplyError};

#[cfg(test)]
mod tests;
