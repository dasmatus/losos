//! An installed app as the box keeps it: the request it came in, its name,
//! its port, its record, and the sentences a request can be turned down with.

mod action;
mod compose_request;
mod ports;
mod record;
mod refusal;
mod sent_files;
mod shape_ctx;

pub use action::Action;
pub use compose_request::ComposeRequest;
pub use ports::Config;
pub use record::{AppKind, Phase, Record};
pub use refusal::{Conflict, Invalid, Refusal};
pub use shape_ctx::ShapeCtx;

pub use crate::RunAs;
