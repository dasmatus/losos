//! An app checked and hardened, before it is made a stack.

use super::{shape::Shaper, SocketScan};
use crate::apps::{Refusal, ShapeCtx};
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use serde_json::Value;

/// What a Compose file becomes. Every service is on the host network under
/// the account's uid, with no capabilities, its data in
/// `/home/<account>/data/apps/<name>`, and reaches the others at
/// `127.0.0.1` by their names (`extra_hosts`).
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Project {
    /// The services, and the files its secrets and configs come from.
    compose: Value,
    /// Folders in the user's data domain to make.
    dirs: Vec<String>,
    /// Services that hold a port, so an update stops the old one first.
    listeners: BTreeSet<String>,
    /// Every TCP port a service listens on.
    ports: Vec<u16>,
    /// The one the page links to.
    primary: Option<u16>,
    /// Image archives in the Nix store, loaded before the stack starts.
    images: Vec<String>,
}

impl Project {
    /// Shape a Compose file to run on this box as `ctx.run_as`, beside the
    /// files the app came with, named relative to its folder.
    ///
    /// # Errors
    /// It asks for what apps here cannot have: a folder of the box, a build.
    pub fn shape(doc: Value, ctx: &ShapeCtx, shipped_files: &[String]) -> Result<Self, Refusal> {
        SocketScan::new(&doc).check()?;
        Shaper::shape(doc, ctx, shipped_files)
    }
}
