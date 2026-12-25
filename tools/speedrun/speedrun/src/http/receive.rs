//! Taking a push: a pack in, workspaces moved fast-forward only.

use std::io::{BufRead, BufReader, BufWriter, Write};

use speedrun_core::hash::ObjectId;
use speedrun_core::store::Store;
use tracing::info;

use crate::error::{Area, Result};
use crate::mirror::Mirror;
use crate::prelude::*;
use crate::repo::FsStore;

use super::heads::Heads;
use super::pack::Pack;
use super::server::Server;

/// One "update <workspace> <old|-> <new>" line.
struct Update {
    workspace: String,
    old: Option<ObjectId>,
    new: ObjectId,
}

impl Update {
    fn parse(line: &str) -> Result<Update> {
        let parts: Vec<&str> = line.split(' ').collect();
        let ["update", ws, old, new] = parts[..] else {
            return Err(Area::Http.fail(format!("not an update: {line}")));
        };
        if ws != "main" {
            ws.valid_workspace_name()?;
        }
        let old = if old == "-" {
            None
        } else {
            Some(ObjectId::from_hex(old)?)
        };
        Ok(Update {
            workspace: ws.to_string(),
            old,
            new: ObjectId::from_hex(new)?,
        })
    }

    /// Why the update may not land, if it may not.
    fn refusal(&self, store: &mut FsStore, now: Option<ObjectId>) -> Result<Option<&'static str>> {
        if now != self.old {
            return Ok(Some("the workspace moved on the server: pull first"));
        }
        if !store.has(&self.new)? {
            return Ok(Some("the pushed snapshot did not arrive"));
        }
        match now.filter(|o| *o != self.new) {
            Some(o) if !matches!(store.is_ancestor(o, self.new), Ok(true)) => {
                Ok(Some("not a fast-forward: pull first"))
            }
            _ => Ok(None),
        }
    }
}

impl Server<'_> {
    /// Take a pack and move workspaces. With a git repository, under
    /// the mirror's lock the store first catches up with git, then the
    /// workspaces move, then git is brought in line.
    pub(crate) fn receive(&self) -> Result<()> {
        let mirror = Mirror::new(self.common());
        let lock = self.git_dir().map(|_| mirror.lock()).transpose()?;
        if let (Some(lock), Some(git_dir)) = (&lock, self.git_dir()) {
            mirror.import_locked(lock, git_dir)?;
        }
        let mut store = FsStore::new(self.common());
        let mut input = BufReader::with_capacity(1 << 16, std::io::stdin().lock());
        let mut updates = Vec::new();
        let mut line = String::new();
        while input.read_line(&mut line)? > 0 && line != "\n" {
            updates.push(Update::parse(line.trim_end_matches('\n'))?);
            line.clear();
        }
        let carried = Pack::read(&mut store, &mut input)?;
        let current = Heads::of_store(self.common());
        let dir = self.common().join("refs/workspaces");
        std::fs::create_dir_all(&dir)?;
        let mut out = BufWriter::new(std::io::stdout().lock());
        for update in updates {
            let ws = &update.workspace;
            match update.refusal(&mut store, current.value().get(ws).copied())? {
                None => {
                    dir.join(ws).write_ref(update.new)?;
                    writeln!(out, "ok {ws}")?;
                }
                Some(reason) => writeln!(out, "ng {ws} {reason}")?,
            }
        }
        if let (Some(lock), Some(git_dir)) = (&lock, self.git_dir()) {
            mirror.export_locked(lock, git_dir)?;
        }
        out.flush()?;
        info!(
            objects = carried.objects(),
            bytes = carried.bytes(),
            "receive"
        );
        Ok(())
    }
}
