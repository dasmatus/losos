//! The mesh's Docker Swarm, as the registrar drives it: the Engine API of
//! the edge's own mesh daemon, over its Unix socket (`--engine-socket`).
//! [`Engine`] is every call, written once over one method that sends a
//! request; [`Socket`] is the real sender and a test brings its own.

mod calls;
mod error;
mod nodes;
mod services;
mod socket;
mod task;

#[cfg(test)]
pub(crate) mod fake;
#[cfg(test)]
mod tests;

pub use calls::Engine;
pub use error::EngineError;
pub use nodes::Nodes;
pub use services::Services;
pub use socket::Socket;
pub use task::Task;

/// One request to the engine.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    pub method: reqwest::Method,
    /// The path and query, each value already encoded.
    pub path: String,
    pub body: Option<serde_json::Value>,
    /// The most bytes of answer to read.
    pub cap: usize,
    /// Whether to keep the first `cap` bytes of a longer answer.
    pub cut: bool,
}

/// What the engine answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
}
