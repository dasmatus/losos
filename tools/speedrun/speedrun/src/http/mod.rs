//! speedrun over HTTP(S): what a Repos server answers and how the
//! CLI talks to it. The calls and the pack format are in
//! tools/speedrun/README.md under "Sync over HTTP".

mod client;
mod credential;
mod heads;
mod pack;
mod receive;
mod remote;
mod scratch;
mod server;
mod target;

pub(crate) use pack::{Pack, Packed};
pub(crate) use server::Server;
pub(crate) use target::Target;
