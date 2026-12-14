//! Writing fast-import commands: blobs, commits and their changes.

use std::collections::HashMap;
use std::io::{self, Write};

use speedrun_core::gitstream::quote_path;
use speedrun_core::object::{Commit, MODE_GITLINK};
use speedrun_core::store::blob_bytes;
use speedrun_core::tree::{ChangeKind, PathChange};
use speedrun_core::ObjectId;

use crate::error::Result;
use crate::repo::FsStore;

/// The marks handed out so far.
#[derive(Default)]
pub(crate) struct Marks {
    next: u64,
    pub(crate) blobs: HashMap<ObjectId, u64>,
    pub(crate) commits: HashMap<ObjectId, u64>,
}

impl Marks {
    pub(crate) fn take(&mut self) -> u64 {
        self.next += 1;
        self.next
    }
}

/// Every blob of `changes` not sent yet, under a new mark.
pub(crate) fn new_blobs(
    writer: &mut impl Write,
    store: &mut FsStore,
    marks: &mut Marks,
    changes: &[PathChange],
) -> Result<()> {
    for change in changes {
        if change.new_mode == Some(MODE_GITLINK) {
            continue;
        }
        let Some(blob) = change.new else { continue };
        if marks.blobs.contains_key(&blob) {
            continue;
        }
        let mark = marks.take();
        marks.blobs.insert(blob, mark);
        let data = blob_bytes(store, &blob)?;
        writeln!(writer, "blob\nmark :{mark}\ndata {}", data.len())?;
        writer.write_all(&data)?;
        writeln!(writer)?;
    }
    Ok(())
}

/// A commit's header: its mark, identity, message and parents.
pub(crate) fn header(
    writer: &mut impl Write,
    branch: &str,
    mark: u64,
    c: &Commit,
    commit_marks: &HashMap<ObjectId, u64>,
) -> io::Result<()> {
    let ident = format_ident(&c.author, c.time);
    writeln!(writer, "commit refs/heads/{branch}\nmark :{mark}")?;
    writeln!(writer, "author {ident}\ncommitter {ident}")?;
    writeln!(writer, "data {}", c.message.len())?;
    writer.write_all(c.message.as_bytes())?;
    writeln!(writer)?;
    match c.parents.first().and_then(|p| commit_marks.get(p)) {
        Some(p) => writeln!(writer, "from :{p}")?,
        None => writeln!(writer, "deleteall")?,
    }
    for extra in c.parents.iter().skip(1) {
        if let Some(m) = commit_marks.get(extra) {
            writeln!(writer, "merge :{m}")?;
        }
    }
    Ok(())
}

/// The commit's file lines, `D` for a removal and `M` for the rest.
pub(crate) fn file_lines(
    writer: &mut impl Write,
    changes: &[PathChange],
    blob_marks: &HashMap<ObjectId, u64>,
) -> io::Result<()> {
    for change in changes {
        let path = quote_path(&change.path);
        if matches!(change.kind, ChangeKind::Deleted) {
            writeln!(writer, "D {path}")?;
            continue;
        }
        let mode = change.new_mode.unwrap_or(0o100644);
        let Some(blob) = change.new else { continue };
        if mode == MODE_GITLINK {
            let Some(sha) = blob.as_gitlink() else {
                continue;
            };
            let hex = ObjectId::gitlink_id(&sha).to_hex();
            writeln!(writer, "M {mode:o} {} {path}", &hex[..40])?;
        } else if let Some(m) = blob_marks.get(&blob) {
            writeln!(writer, "M {mode:o} :{m} {path}")?;
        }
    }
    Ok(())
}

fn format_ident(author: &str, time: i64) -> String {
    let (name, email) = match (author.find('<'), author.find('>')) {
        (Some(a), Some(b)) if a < b => (
            author[..a].trim().to_string(),
            author[a + 1..b].trim().to_string(),
        ),
        _ => (author.trim().to_string(), String::new()),
    };
    let name = if name.is_empty() {
        "speedrun".to_string()
    } else {
        name
    };
    format!("{name} <{email}> {time} +0000")
}
