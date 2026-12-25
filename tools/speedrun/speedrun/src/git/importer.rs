//! Applying fast-export items to the store: blobs, branch resets
//! and commits, tracked by fast-export's marks.

use crate::prelude::*;
use std::collections::{BTreeMap, HashMap};

use speedrun_core::gitstream::ExportItem;
use speedrun_core::object::{Commit, Object};
use speedrun_core::store::Store;
use speedrun_core::ObjectId;

use crate::error::Result;
use crate::repo::{FsStore, Repo};

#[derive(losos_fields::Fields)]
#[fields(get(branch_head, commits), edit(commits))]
pub(crate) struct Importer<'r> {
    repo: &'r Repo,
    blob_marks: HashMap<u64, ObjectId>,
    commit_marks: HashMap<u64, ObjectId>,
    // Tree ids by mark, instead of a retained full FileMap per
    // commit: each commit applies its fast-export delta to its
    // parent tree's spine (apply_changes), so import is
    // O(changes x depth) per commit, not O(commits x files).
    tree_marks: HashMap<u64, ObjectId>,
    empty_tree: ObjectId,
    branch_tree: BTreeMap<String, ObjectId>,
    /// Each imported branch's tip.
    branch_head: BTreeMap<String, ObjectId>,
    commits: usize,
}

impl<'r> Importer<'r> {
    pub(crate) fn new(repo: &'r Repo, store: &mut FsStore) -> Result<Self> {
        let empty = Object::Tree(Vec::new());
        let empty_tree = empty.id();
        store.put_known(empty_tree, &empty)?;
        Ok(Self {
            repo,
            blob_marks: HashMap::new(),
            commit_marks: HashMap::new(),
            tree_marks: HashMap::new(),
            empty_tree,
            branch_tree: BTreeMap::new(),
            branch_head: BTreeMap::new(),
            commits: 0,
        })
    }

    pub(crate) fn apply(&mut self, store: &mut FsStore, item: ExportItem) -> Result<()> {
        match item {
            ExportItem::Blob { mark, data } => {
                let id = store.blob_from_data(&data)?;
                self.blob_marks.insert(mark, id);
            }
            ExportItem::Reset { reference, from } => self.reset(&reference, from),
            commit @ ExportItem::Commit { .. } => self.commit(store, commit)?,
        }
        Ok(())
    }

    fn tree_at(&self, mark: Option<u64>) -> Option<ObjectId> {
        mark.and_then(|m| self.tree_marks.get(&m).copied())
    }

    fn reset(&mut self, reference: &str, from: Option<u64>) {
        let Some(branch) = reference.short_ref() else {
            return;
        };
        if let Some(id) = from.and_then(|m| self.commit_marks.get(&m)) {
            self.branch_head.insert(branch.clone(), *id);
        }
        let tree = self.tree_at(from).unwrap_or(self.empty_tree);
        self.branch_tree.insert(branch, tree);
    }

    /// The first parent's commit, then each merge once.
    fn parents(&self, from: Option<u64>, merges: &[u64]) -> Vec<ObjectId> {
        let mut parents = Vec::new();
        for m in from.iter().chain(merges) {
            if let Some(id) = self.commit_marks.get(m) {
                if !parents.contains(id) {
                    parents.push(*id);
                }
            }
        }
        parents
    }

    fn commit(&mut self, store: &mut FsStore, item: ExportItem) -> Result<()> {
        let ExportItem::Commit {
            reference,
            mark,
            author,
            message,
            from,
            merges,
            changes,
            delete_all,
        } = item
        else {
            return Ok(());
        };
        let Some(branch) = reference.short_ref() else {
            return Ok(());
        };
        self.commits += 1;
        let base_tree = if delete_all {
            self.empty_tree
        } else if from.is_some() {
            self.tree_at(from).unwrap_or(self.empty_tree)
        } else {
            self.branch_tree
                .get(&branch)
                .copied()
                .unwrap_or(self.empty_tree)
        };
        let ops = store.tree_ops(&self.blob_marks, &changes)?;
        let tree = store.apply_changes(Some(base_tree), &ops)?;
        let (ident, time) = match author {
            Some(i) => (i.name_email().clone(), i.time()),
            None => (self.repo.author(), crate::repo::UnixSecs::now().value()),
        };
        let commit = Commit::build()
            .tree(tree)
            .parents(self.parents(from, &merges))
            .message(String::from_utf8_lossy(&message).into_owned())
            .author(ident)
            .time(time)
            .git(None)
            .done();
        let id = store.put(&Object::Commit(commit))?;
        if let Some(m) = mark {
            self.commit_marks.insert(m, id);
            self.tree_marks.insert(m, tree);
        }
        self.branch_tree.insert(branch.clone(), tree);
        self.branch_head.insert(branch, id);
        Ok(())
    }
}
