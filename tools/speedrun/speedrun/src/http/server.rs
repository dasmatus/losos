//! The server half: `speedrun serve refs|upload|receive`, stdin to
//! stdout, which the Repos server pipes HTTP through.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

use speedrun_core::hash::ObjectId;
use speedrun_core::store::Store;
use speedrun_core::sync::{plan_transfer_multi, reachable_multi};
use tracing::info;

use crate::error::{Area, Result};
use crate::mirror::Mirror;
use crate::repo::FsStore;

use super::heads::Heads;
use super::pack::Pack;

/// A bare store, and the git repository it mirrors if there is one.
pub struct Server<'a> {
    pub(super) common: &'a Path,
    pub(super) git_dir: Option<&'a Path>,
}

impl<'a> Server<'a> {
    pub fn new(common: &'a Path, git_dir: Option<&'a Path>) -> Server<'a> {
        Server { common, git_dir }
    }

    /// Take in what git got a moment ago, before answering.
    fn catch_up(&self) -> Result<()> {
        if let Some(git_dir) = self.git_dir {
            Mirror::new(self.common).import(git_dir)?;
        }
        Ok(())
    }

    /// List the workspaces and their heads.
    pub fn refs(&self) -> Result<()> {
        self.catch_up()?;
        let mut out = BufWriter::new(std::io::stdout().lock());
        Heads::of_store(self.common).write(&mut out)?;
        out.flush()?;
        Ok(())
    }

    /// Send what the "want" lines reach and the "have" lines do not. Only
    /// a workspace's head may be wanted, as git's upload-pack does, so a
    /// history a force push dropped is not fetchable by its id.
    pub fn upload(&self) -> Result<()> {
        self.catch_up()?;
        let heads = Heads::of_store(self.common);
        let mut store = FsStore::new(self.common);
        let mut wants = Vec::new();
        let mut haves = Vec::new();
        for line in BufReader::new(std::io::stdin().lock()).lines() {
            let line = line?;
            if let Some(hex) = line.strip_prefix("want ") {
                let id = ObjectId::from_hex(hex)?;
                if !heads.holds(&id) || !store.has(&id)? {
                    return Err(Area::Http.fail(format!("no workspace head {} here", id.short())));
                }
                wants.push(id);
            } else if let Some(hex) = line.strip_prefix("have ") {
                let id = ObjectId::from_hex(hex)?;
                if store.has(&id)? {
                    haves.push(id);
                }
            } else if line.is_empty() {
                break;
            }
        }
        let exclude = if haves.is_empty() {
            BTreeSet::new()
        } else {
            reachable_multi(&mut store, &haves)?
        };
        let plan = plan_transfer_multi(&mut store, &wants, &exclude)?;
        let mut out = BufWriter::with_capacity(1 << 16, std::io::stdout().lock());
        let bytes = Pack::write(&store, &plan, &mut out)?;
        out.flush()?;
        info!(objects = plan.len(), bytes, "upload");
        Ok(())
    }
}
