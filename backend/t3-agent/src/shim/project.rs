//! From the folder an agent works in to the folders that are kept in step.

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use losos_t3_core::{FilePath, GitIndex, Root, Sort};

use super::linked::Linked;
use super::plain::Plain;

/// Reads git's own files. No git is run: its settings could run programs.
/// An agent may have written any of them, and put a symlink anywhere.
pub(crate) struct Project;

impl Project {
    /// The working tree `folder` is in, or else the folder itself, and the
    /// git folder when that lies elsewhere. Nothing for the home folder, for
    /// what is not below it and for what is no project.
    pub(crate) fn of(home: &FilePath, folder: &FilePath) -> Vec<Root> {
        let real = fs::canonicalize(Self::place(folder)).ok();
        let real = real.filter(|folder| folder.is_dir());
        let Some(folder) = real.as_deref().and_then(Self::path) else {
            return Vec::new();
        };
        if !Self::may_be(home, &folder) {
            return Vec::new();
        }
        let mut top = Some(folder.clone());
        while let Some(at) = top.filter(|at| home.within(at).is_some()) {
            let git = Self::place(&at).join(".git");
            if git.is_dir() {
                return vec![Self::tree(at, &git)];
            }
            if git.is_file() {
                return Self::linked(home, at);
            }
            top = at.parent();
        }
        vec![Root::new(folder, Sort::Project)]
    }

    /// Hidden folders below home hold keys and what T3 Code itself keeps.
    /// The kernel follows a symlink to one before anybody can ask, and an
    /// agent can make one. Only worktrees lie in them.
    fn may_be(home: &FilePath, folder: &FilePath) -> bool {
        let Some(inside) = home.within(folder) else {
            return false;
        };
        let mut parts = inside.split(|byte| *byte == b'/');
        let hidden = parts.next().is_some_and(|part| part.starts_with(b"."));
        let may = !hidden || (parts.next() == Some(b"worktrees") && parts.next().is_some());
        if !may {
            eprintln!("losos-t3-shim: {} is no project", folder.shown());
        }
        may
    }

    /// A worktree or a submodule: its `.git` is a file that leads on.
    fn linked(home: &FilePath, top: FilePath) -> Vec<Root> {
        let Some(linked) = Linked::find(&Self::place(&top)) else {
            return vec![Root::new(top, Sort::Project)];
        };
        let common = Self::path(linked.common());
        let common = common.filter(|common| Self::may_be(home, common));
        let mut roots = vec![Self::tree(top, linked.own())];
        roots.extend(common.map(|common| Root::new(common, Sort::Git)));
        roots
    }

    fn tree(top: FilePath, git: &Path) -> Root {
        let index = Plain::read(&git.join("index"));
        let index = index.and_then(|bytes| GitIndex::read(&bytes).ok());
        Root::new(top, Sort::Project).keeping(index.unwrap_or_default().folders())
    }

    fn place(path: &FilePath) -> PathBuf {
        OsStr::from_bytes(path.bytes()).into()
    }

    fn path(place: &Path) -> Option<FilePath> {
        FilePath::new(place.as_os_str().as_bytes()).ok()
    }
}
