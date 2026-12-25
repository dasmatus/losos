//! Every workspace's history as one fast-import stream.

use crate::prelude::*;
use speedrun_core::Commit;
use std::io::Write;

use super::emit::Marks;

use super::topo::NamedHeads;
use crate::error::Result;
use crate::repo::{FsStore, Repo};

/// What one export sent: workspaces, commits and the heads.
#[derive(losos_fields::Fields)]
#[fields(get, edit(commits))]
pub(crate) struct Exported {
    workspaces: usize,
    commits: usize,
    heads: NamedHeads,
}

impl Repo {
    pub(crate) fn export_stream(
        &self,
        store: &mut FsStore,
        writer: &mut impl Write,
    ) -> Result<Exported> {
        let rev = self.branch_of_workspace();
        let mut heads: NamedHeads = Vec::new();
        for name in self.workspace_names() {
            if let Some(head) = self.workspace_head(&name)? {
                heads.push((name, head));
            }
        }
        let topo = store.topo_cached(&heads)?;
        let mut marks = Marks::default();
        let mut commits = 0usize;
        for id in topo.order() {
            let Some(c) = topo.commits().get(id) else {
                continue;
            };
            let branch = match topo.owner().get(id) {
                Some(ws) => rev.branch_name(ws),
                None => "main".to_string(),
            };
            let parent_tree = c
                .parents()
                .first()
                .and_then(|p| topo.commits().get(p))
                .map(Commit::tree);
            let changes = store.changed_paths(parent_tree, Some(c.tree()))?;
            writer.new_blobs(store, &mut marks, &changes)?;
            let mark = marks.take();
            writer.commit_header(&branch, mark, c, marks.commits())?;
            writer.file_lines(&changes, marks.blobs())?;
            writeln!(writer)?;
            marks.commits_mut().insert(*id, mark);
            commits += 1;
        }
        // A commit shared by several workspaces was emitted onto one
        // branch; reset every branch to its own workspace head so each
        // tip is exact.
        for (name, head) in &heads {
            if let Some(m) = marks.commits().get(head) {
                let branch = rev.branch_name(name);
                writeln!(writer, "reset refs/heads/{branch}\nfrom :{m}\n")?;
            }
        }
        Ok(Exported {
            workspaces: heads.len(),
            commits,
            heads,
        })
    }
}
