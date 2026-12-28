//! Writing store objects git lacks into one pack.

use speedrun_core::TreeEntry;
use std::collections::HashMap;

use crate::prelude::*;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Mode, Object};

use crate::error::{Area, Result};
use crate::repo::FsStore;

use super::catfile::{CatFile, Kind};
use super::commit::{RawCommit, RawTag};
use super::maps::Maps;
use super::pack::PackWriter;
use super::sha::GitSha;
use super::tree::{GitEntry, GitTree};

#[derive(losos_fields::Fields)]
#[fields(take(pack), build)]
pub(super) struct Exporter {
    store: FsStore,
    maps: Maps,
    check: CatFile,
    pack: PackWriter,
    /// SHA-1s written this run, which git has only once indexed.
    written: HashMap<ObjectId, GitSha>,
}

impl Exporter {
    /// The SHA-1 of an object git already has, or `None`.
    fn present(&mut self, id: &ObjectId) -> Result<Option<GitSha>> {
        if let Some(sha) = self.written.get(id) {
            return Ok(Some(*sha));
        }
        match self.maps.git_of(id) {
            Some(sha) if self.check.has(sha)? => Ok(Some(sha)),
            _ => Ok(None),
        }
    }

    /// What must be exported before `object`.
    fn children(object: &Object) -> Vec<ObjectId> {
        match object {
            Object::Tree(entries) => {
                let links = entries.iter().filter(|e| e.mode() != Mode::Gitlink);
                links.map(TreeEntry::id).collect()
            }
            Object::Commit(c) => c.parents().iter().copied().chain([c.tree()]).collect(),
            Object::Tag(t) => vec![t.target()],
            Object::Blob(_) | Object::Chunk(_) => Vec::new(),
        }
    }

    fn sha_of(&self, id: &ObjectId) -> Result<GitSha> {
        let sha = self
            .written
            .get(id)
            .copied()
            .or_else(|| self.maps.git_of(id));
        sha.ok_or_else(|| Area::Mirror.fail(format!("{} has no git SHA-1 yet", id.short())))
    }

    /// The SHA-1 of `root`, writing it and all it reaches that git
    /// lacks. Iterative, like the import.
    pub(super) fn export(&mut self, root: ObjectId) -> Result<GitSha> {
        let mut stack: Vec<(ObjectId, Option<Object>)> = vec![(root, None)];
        while let Some((id, loaded)) = stack.pop() {
            if self.written.contains_key(&id) {
                continue;
            }
            let Some(object) = loaded else {
                if self.present(&id)?.is_none() {
                    let object = self.store.object(&id)?;
                    let children = Self::children(&object);
                    stack.push((id, Some(object)));
                    stack.extend(children.into_iter().map(|c| (c, None)));
                }
                continue;
            };
            let (kind, data) = self.git_bytes(&id, &object)?;
            let sha = GitSha::of(kind, &data);
            self.pack.add(kind, &data)?;
            self.maps.put(sha, &id)?;
            self.written.insert(id, sha);
        }
        self.sha_of(&root)
    }

    fn git_bytes(&mut self, id: &ObjectId, object: &Object) -> Result<(Kind, Vec<u8>)> {
        Ok(match object {
            Object::Blob(_) => (Kind::Blob, self.store.blob_bytes(id)?),
            Object::Tree(entries) => {
                let mut tree = GitTree::new(Vec::with_capacity(entries.len()));
                for e in entries {
                    let sha = if e.mode() == Mode::Gitlink {
                        let bad = || Area::Mirror.fail(format!("bad gitlink in {}", id.short()));
                        GitSha::new(e.id().as_gitlink().ok_or_else(bad)?)
                    } else {
                        self.sha_of(&e.id())?
                    };
                    let name = e.name().as_bytes().to_vec();
                    tree.value_mut().push(
                        GitEntry::build()
                            .mode(e.mode().bits())
                            .name(name)
                            .sha(sha)
                            .done(),
                    );
                }
                (Kind::Tree, tree.bytes())
            }
            Object::Commit(c) => {
                let parents = c.parents().iter().map(|p| self.sha_of(p));
                let parents = parents.collect::<Result<Vec<_>>>()?;
                let rest = c.git().clone().unwrap_or_else(|| RawCommit::synthesize(c));
                (
                    Kind::Commit,
                    RawCommit::write(self.sha_of(&c.tree())?, &parents, &rest),
                )
            }
            Object::Tag(t) => (Kind::Tag, RawTag::write(self.sha_of(&t.target())?, t.raw())),
            Object::Chunk(_) => {
                return Err(
                    Area::Mirror.fail(format!("{} is a chunk, not a git object", id.short()))
                )
            }
        })
    }
}
