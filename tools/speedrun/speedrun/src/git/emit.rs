//! Writing fast-import commands: blobs, commits and their changes.

use crate::prelude::*;
use std::collections::HashMap;
use std::io::{self, Write};

use speedrun_core::object::{Commit, Mode};
use speedrun_core::tree::{ChangeKind, PathChange};
use speedrun_core::ObjectId;

use crate::error::Result;
use crate::repo::FsStore;

/// The marks handed out so far.
#[derive(Default, losos_fields::Fields)]
#[fields(get(blobs, commits), edit(commits))]
pub(crate) struct Marks {
    next: u64,
    blobs: HashMap<ObjectId, u64>,
    commits: HashMap<ObjectId, u64>,
}

impl Marks {
    pub(crate) fn take(&mut self) -> u64 {
        self.next += 1;
        self.next
    }
}

/// Writing fast-import commands to any writer.
pub(crate) trait FastImportWriter: Write + Sized {
    /// Every blob of `changes` not sent yet, under a new mark.
    fn new_blobs(
        &mut self,
        store: &mut FsStore,
        marks: &mut Marks,
        changes: &[PathChange],
    ) -> Result<()> {
        for change in changes {
            if change.new_mode() == Some(Mode::Gitlink) {
                continue;
            }
            let Some(blob) = change.new() else { continue };
            if marks.blobs.contains_key(&blob) {
                continue;
            }
            let mark = marks.take();
            marks.blobs.insert(blob, mark);
            let data = store.blob_bytes(&blob)?;
            writeln!(self, "blob\nmark :{mark}\ndata {}", data.len())?;
            self.write_all(&data)?;
            writeln!(self)?;
        }
        Ok(())
    }

    /// A commit's header: its mark, identity, message and parents.
    fn commit_header(
        &mut self,
        branch: &str,
        mark: u64,
        c: &Commit,
        commit_marks: &HashMap<ObjectId, u64>,
    ) -> io::Result<()> {
        let ident = c.author().git_ident(c.time());
        writeln!(self, "commit refs/heads/{branch}\nmark :{mark}")?;
        writeln!(self, "author {ident}\ncommitter {ident}")?;
        writeln!(self, "data {}", c.message().len())?;
        self.write_all(c.message().as_bytes())?;
        writeln!(self)?;
        match c.parents().first().and_then(|p| commit_marks.get(p)) {
            Some(p) => writeln!(self, "from :{p}")?,
            None => writeln!(self, "deleteall")?,
        }
        for extra in c.parents().iter().skip(1) {
            if let Some(m) = commit_marks.get(extra) {
                writeln!(self, "merge :{m}")?;
            }
        }
        Ok(())
    }

    /// The commit's file lines, `D` for a removal and `M` for the rest.
    fn file_lines(
        &mut self,
        changes: &[PathChange],
        blob_marks: &HashMap<ObjectId, u64>,
    ) -> io::Result<()> {
        for change in changes {
            let path = change.path().quote_path();
            if matches!(*change.kind(), ChangeKind::Deleted) {
                writeln!(self, "D {path}")?;
                continue;
            }
            let mode = change.new_mode().unwrap_or(Mode::File);
            let Some(blob) = change.new() else { continue };
            if mode == Mode::Gitlink {
                let Some(sha) = blob.as_gitlink() else {
                    continue;
                };
                let hex = ObjectId::gitlink_id(&sha).to_hex();
                writeln!(self, "M {mode:o} {} {path}", &hex[..40])?;
            } else if let Some(m) = blob_marks.get(&blob) {
                writeln!(self, "M {mode:o} :{m} {path}")?;
            }
        }
        Ok(())
    }
}

impl<W: Write> FastImportWriter for W {}

/// An author line as git wants it: `Name <email> time +0000`.
pub(crate) trait GitIdent {
    fn git_ident(&self, time: i64) -> String;
}

impl GitIdent for str {
    fn git_ident(&self, time: i64) -> String {
        let (name, email) = match (self.find('<'), self.find('>')) {
            (Some(a), Some(b)) if a < b => (
                self[..a].trim().to_string(),
                self[a + 1..b].trim().to_string(),
            ),
            _ => (self.trim().to_string(), String::new()),
        };
        let name = if name.is_empty() {
            "speedrun".to_string()
        } else {
            name
        };
        format!("{name} <{email}> {time} +0000")
    }
}
