//! Every workspace's history as one fast-import stream.

use std::io::Write;

use speedrun_core::tree::changed_paths;

use super::emit::{file_lines, header, new_blobs, Marks};
use super::names::{branch_name, branch_of_workspace};
use super::topo::{topo_cached, NamedHeads};
use crate::error::Result;
use crate::repo::{FsStore, Repo};

/// What one export sent: workspaces, commits and the heads.
pub(crate) struct Exported {
    pub(crate) workspaces: usize,
    pub(crate) commits: usize,
    pub(crate) heads: NamedHeads,
}

pub(crate) fn export_stream(
    repo: &Repo,
    store: &mut FsStore,
    writer: &mut impl Write,
) -> Result<Exported> {
    let rev = branch_of_workspace(repo);
    let mut heads: NamedHeads = Vec::new();
    for name in repo.workspace_names()? {
        if let Some(head) = repo.workspace_head(&name)? {
            heads.push((name, head));
        }
    }
    let topo = topo_cached(store, &heads)?;
    let mut marks = Marks::default();
    let mut commits = 0usize;
    for id in &topo.order {
        let Some(c) = topo.commits.get(id) else {
            continue;
        };
        let branch = match topo.owner.get(id) {
            Some(ws) => branch_name(&rev, ws),
            None => "main".to_string(),
        };
        let parent_tree = c
            .parents
            .first()
            .and_then(|p| topo.commits.get(p))
            .map(|p| p.tree);
        let changes = changed_paths(store, parent_tree, Some(c.tree))?;
        new_blobs(writer, store, &mut marks, &changes)?;
        let mark = marks.take();
        header(writer, &branch, mark, c, &marks.commits)?;
        file_lines(writer, &changes, &marks.blobs)?;
        writeln!(writer)?;
        marks.commits.insert(*id, mark);
        commits += 1;
    }
    // A commit shared by several workspaces was emitted onto one
    // branch; reset every branch to its own workspace head so each
    // tip is exact.
    for (name, head) in &heads {
        if let Some(m) = marks.commits.get(head) {
            let branch = branch_name(&rev, name);
            writeln!(writer, "reset refs/heads/{branch}\nfrom :{m}\n")?;
        }
    }
    Ok(Exported {
        workspaces: heads.len(),
        commits,
        heads,
    })
}
