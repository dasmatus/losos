//! Everything a set of commits or a tree reaches.

use super::ShallowObjects;
use crate::error::Result;
use crate::object::{Mode, Object};
use crate::store::{Shallow, Store};
use crate::ObjectId;
use alloc::{collections::BTreeSet, vec::Vec};

pub trait Reach: Store + Sized {
    /// Every object reachable from any of `roots`, each expanded once.
    /// # Errors
    /// Fails when the store cannot read an object.
    fn reachable_multi(&mut self, roots: &[ObjectId]) -> Result<BTreeSet<ObjectId>> {
        let (seen, _) = self.reachable_present(roots, None)?;
        Ok(seen)
    }

    /// Like [`reachable_multi`], but ids missing from `present` are reported
    /// rather than failing, so `verify` can list them.
    /// # Errors
    /// Fails when the store cannot read an object.
    fn reachable_present(
        &mut self,
        roots: &[ObjectId],
        present: Option<&BTreeSet<ObjectId>>,
    ) -> Result<(BTreeSet<ObjectId>, BTreeSet<ObjectId>)> {
        let hints: Vec<(ObjectId, Hint)> = roots.iter().map(|r| (*r, Hint::Unknown)).collect();
        let (order, missing) = self.walk_objects(&hints, present)?;
        Ok((order.into_iter().collect(), missing))
    }

    /// Walks from `roots`, checking chunks against `present` without opening
    /// them; returns first-reached order and the ids `present` lacks.
    /// # Errors
    /// Fails when the store cannot read an object.
    fn walk_objects(
        &mut self,
        roots: &[(ObjectId, Hint)],
        present: Option<&BTreeSet<ObjectId>>,
    ) -> Result<(Vec<ObjectId>, BTreeSet<ObjectId>)> {
        let mut seen = BTreeSet::new();
        let mut order: Vec<ObjectId> = Vec::new();
        let mut missing = BTreeSet::new();
        let mut stack: Vec<(ObjectId, Hint)> = roots.iter().rev().copied().collect();
        while let Some((id, hint)) = stack.pop() {
            if let Some(present) = present {
                if !present.contains(&id) {
                    missing.insert(id);
                    continue;
                }
            }
            if !seen.insert(id) {
                continue;
            }
            order.push(id);
            if hint == Hint::Chunk {
                continue;
            }
            match self.shallow_object(&id)? {
                Shallow::Full(Object::Commit(c)) => {
                    stack.push((c.tree(), Hint::Tree));
                    for par in c.parents().iter().rev() {
                        stack.push((*par, Hint::Commit));
                    }
                }
                Shallow::Full(Object::Tree(entries)) => {
                    // A gitlink names a commit of another repository,
                    // not an object of this store.
                    for e in entries.iter().rev().filter(|e| e.mode() != Mode::Gitlink) {
                        let h = if e.mode() == Mode::Dir {
                            Hint::Tree
                        } else {
                            Hint::Blob
                        };
                        stack.push((e.id(), h));
                    }
                }
                Shallow::Full(Object::Blob(chunks)) => {
                    for c in chunks.iter().rev() {
                        stack.push((*c, Hint::Chunk));
                    }
                }
                Shallow::Full(Object::Tag(t)) => stack.push((t.target(), Hint::Unknown)),
                Shallow::Chunk | Shallow::Full(_) => {}
            }
        }
        Ok((order, missing))
    }

    /// Every object a snapshot reaches: the commit, its tree, every blob and
    /// chunk below, and all ancestors. Sync plans against this set, not file
    /// names, so nothing the remote holds is sent twice.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn reachable(&mut self, head: ObjectId) -> Result<BTreeSet<ObjectId>> {
        self.reachable_multi(&[head])
    }

    /// Every object under a tree (blobs, chunks, subtrees), for pinning
    /// non-snapshot trees such as cached artifacts in the same store.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn reachable_tree(&mut self, tree: ObjectId) -> Result<BTreeSet<ObjectId>> {
        self.reachable_multi(&[tree])
    }
}

impl<S: Store> Reach for S {}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    Unknown,
    Commit,
    Tree,
    Blob,
    Chunk,
}
