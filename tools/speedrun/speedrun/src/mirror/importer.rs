//! Taking git objects into the store, each once.

use super::tree::GitEntry;
use crate::prelude::*;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Commit, Mode, Object, Tag, TreeEntry};

use crate::error::{Area, Result};
use crate::repo::FsStore;

use super::catfile::{CatFile, Kind};
use super::commit::{RawCommit, RawTag};
use super::maps::Maps;
use super::sha::GitSha;
use super::tree::GitTree;

/// A git object read, waiting for what it names to be imported.
enum Pending {
    Tree(GitTree, Vec<u8>),
    Commit(RawCommit),
    Tag(RawTag),
}

#[derive(losos_fields::Fields)]
#[fields(get(objects), build)]
pub(super) struct Importer {
    store: FsStore,
    maps: Maps,
    cat: CatFile,
    objects: usize,
}

impl Pending {
    /// What must be imported before this object can be built.
    fn children(&self) -> Vec<GitSha> {
        match self {
            Pending::Tree(tree, _) => {
                let links = tree
                    .value()
                    .iter()
                    .filter(|e| e.mode() != Mode::Gitlink.bits());
                links.map(GitEntry::sha).collect()
            }
            Pending::Commit(c) => c.parents().iter().copied().chain([c.tree()]).collect(),
            Pending::Tag(t) => vec![t.target()],
        }
    }
}

impl Importer {
    /// The speedrun id of `root`, importing it and all it reaches
    /// that is new. Iterative, so a long history fits the stack.
    pub(super) fn resolve(&mut self, root: GitSha) -> Result<ObjectId> {
        let mut stack: Vec<(GitSha, Option<Pending>)> = vec![(root, None)];
        while let Some((sha, pending)) = stack.pop() {
            if self.maps.speedrun_of(sha).is_some() {
                continue;
            }
            let Some(pending) = pending else {
                if let Some(pending) = self.read(sha)? {
                    let children = pending.children();
                    stack.push((sha, Some(pending)));
                    stack.extend(children.into_iter().map(|c| (c, None)));
                }
                continue;
            };
            let id = self.make(sha, pending)?;
            self.keep(sha, &id)?;
        }
        self.mapped(root)
    }

    fn keep(&mut self, sha: GitSha, id: &ObjectId) -> Result<()> {
        self.objects += 1;
        self.maps.put(sha, id)
    }

    /// Read one object; a blob is stored at once.
    fn read(&mut self, sha: GitSha) -> Result<Option<Pending>> {
        let (kind, raw) = self.cat.read(sha)?.ok_or_else(|| {
            Area::Mirror
                .fail(format!("git object {sha} is missing"))
                .help("the git repository is incomplete (shallow or corrupt)")
        })?;
        Ok(Some(match kind {
            Kind::Blob => {
                let id = self.store.blob_from_data(&raw)?;
                self.keep(sha, &id)?;
                return Ok(None);
            }
            Kind::Tree => Pending::Tree(GitTree::parse(&raw)?, raw),
            Kind::Commit => Pending::Commit(RawCommit::parse(&raw)?),
            Kind::Tag => Pending::Tag(RawTag::parse(&raw)?),
        }))
    }

    fn mapped(&self, sha: GitSha) -> Result<ObjectId> {
        let id = self.maps.speedrun_of(sha);
        id.ok_or_else(|| Area::Mirror.fail(format!("{sha} was not imported first")))
    }

    fn make(&mut self, sha: GitSha, pending: Pending) -> Result<ObjectId> {
        let object = match pending {
            Pending::Tree(tree, raw) => self.tree(sha, tree, &raw)?,
            Pending::Commit(c) => {
                let said = c.describe();
                let parents = c.parents().iter().map(|p| self.mapped(*p));
                let (tree, parents) = (self.mapped(c.tree())?, parents.collect::<Result<_>>()?);
                let (author, time, message) = said.into_parts();
                Object::Commit(
                    Commit::build()
                        .tree(tree)
                        .parents(parents)
                        .message(message)
                        .author(author)
                        .time(time)
                        .git(Some(c.into_rest()))
                        .done(),
                )
            }
            Pending::Tag(t) => Object::Tag(Tag::new(self.mapped(t.target())?, t.into_rest())),
        };
        Ok(self.store.put(&object)?)
    }

    /// Only trees git itself would write survive the round trip; the
    /// rest are refused rather than given a new SHA-1.
    fn tree(&self, sha: GitSha, mut tree: GitTree, raw: &[u8]) -> Result<Object> {
        if tree.bytes() != raw {
            return Err(Area::Mirror
                .fail(format!("git tree {sha} is not in canonical form"))
                .help("git fsck names the problem (zero-padded mode or unsorted entries)"));
        }
        let mut out = Vec::with_capacity(tree.value().len());
        for e in tree.into_value() {
            let (bits, name, sha) = e.into_parts();
            let name = String::from_utf8(name).map_err(|_| {
                Area::Mirror.fail(format!("tree {sha} has a file name that is not UTF-8"))
            })?;
            let mode = Mode::from_bits(bits)
                .ok()
                .filter(|m| m.bits() == bits)
                .ok_or_else(|| Area::Mirror.fail(format!("tree {sha} has mode {bits:o}")))?;
            let id = if mode == Mode::Gitlink {
                ObjectId::gitlink_id(&sha.value())
            } else {
                self.mapped(sha)?
            };
            out.push(TreeEntry::build().name(name).mode(mode).id(id).done());
        }
        out.sort_by(|a, b| a.name().cmp(b.name()));
        Ok(Object::Tree(out))
    }
}
