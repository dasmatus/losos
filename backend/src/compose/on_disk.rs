//! Writing an app's stack to disk, as root.
//!
//! What a stack is deployed from is root's, in [`super::StackPlace::root`]. The
//! app's data is in the account's home, where any part can become a symlink
//! at any moment, so each level is opened in turn without following links.

use super::mounted_files::MountedFiles;
use super::service_data::ServiceData;
use super::{AccessGrant, Image, Project, Stack, Tree};
use crate::apps::{RunAs, ShapeCtx};
use rustix::fs::{fchmod, fchown, fstat, mkdirat, Gid, Mode, Uid, CWD};
use rustix::io::Errno;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Component, Path, PathBuf};

/// The stack of one app or service on disk, for the account it runs as.
pub struct OnDisk<'a> {
    ctx: &'a ShapeCtx,
    /// The uid of `docker-<account>`, which gets search down to the data.
    daemon: Option<u32>,
}

impl<'a> OnDisk<'a> {
    #[must_use]
    pub fn new(ctx: &'a ShapeCtx, daemon: Option<u32>) -> Self {
        Self { ctx, daemon }
    }

    fn run_as(&self) -> RunAs {
        self.ctx.run_as()
    }

    /// Write the stack for the deploy script, in `held` or where it looks
    /// for the next one, lay out the files it mounts and make its folders.
    ///
    /// # Errors
    /// A sentence naming the step that failed.
    pub fn write(
        &self,
        project: &Project,
        stack: &Stack,
        source: Option<&Path>,
        held: Option<&Path>,
    ) -> Result<(), String> {
        let next = PathBuf::from(self.ctx.place().held());
        Self::keep_held(project, stack, held.unwrap_or(&next))
            .map_err(|e| format!("The app's stack could not be written ({e})."))?;
        MountedFiles::new(self.ctx)
            .lay_out(stack, source)
            .map_err(|e| format!("The app's files could not be laid out ({e})."))?;
        if let Some(data) = self.ctx.service() {
            return ServiceData::new(Path::new(data), self.daemon)
                .make(project.dirs())
                .map_err(|e| format!("The service's folders could not be made ({e})."));
        }
        for dir in project.dirs() {
            self.make_data(Path::new(dir)).map_err(|e| {
                format!(
                    "The app's folder could not be made in the {} side ({e}).",
                    self.run_as().as_str()
                )
            })?;
        }
        Ok(())
    }

    /// What the deploy script reads: `stack.json` and its secrets and
    /// configs, `archives.txt` to load and `images.txt` to have.
    fn keep_held(project: &Project, stack: &Stack, held: &Path) -> std::io::Result<()> {
        if held.exists() {
            std::fs::remove_dir_all(held)?;
        }
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(held)?;
        let lines = |all: Vec<String>| {
            all.iter()
                .fold(String::new(), |text, one| text + one.as_str() + "\n")
        };
        let wanted = stack.images().iter().map(Image::line);
        std::fs::write(held.join("images.txt"), lines(wanted.collect()))?;
        std::fs::write(held.join("archives.txt"), lines(project.images().clone()))?;
        for (name, bytes) in stack.shares() {
            std::fs::write(held.join(name), bytes)?;
        }
        std::fs::write(
            held.join("stack.json"),
            serde_json::to_vec_pretty(stack.doc())?,
        )
    }

    /// Make the data folder `dir` and every level above it from the
    /// account's home down.
    fn make_data(&self, dir: &Path) -> std::io::Result<()> {
        let apps_root = PathBuf::from(self.run_as().apps_root());
        let home = PathBuf::from("/home").join(self.run_as().as_str());
        if let Some(daemon) = self.daemon {
            let search = AccessGrant::new(daemon, 1);
            let mut at = Tree::open_dir(CWD, &home)?;
            search.put_on(&at, fstat(&at)?.st_mode)?;
            at = Tree::open_dir(&at, Path::new("data"))?;
            search.put_on(&at, fstat(&at)?.st_mode)?;
        }
        self.make_owned(&apps_root, dir)
    }

    /// Make `dir` and every level from the apps root down, never through a
    /// link: the levels are the account's, `dir` the container's user's.
    ///
    /// # Errors
    /// A level that is a link, or one that cannot be made or handed over.
    pub fn make_owned(&self, apps_root: &Path, dir: &Path) -> std::io::Result<()> {
        let outside = |what: &Path| {
            std::io::Error::other(format!("{} is not a folder of the app", what.display()))
        };
        let rel = dir.strip_prefix(apps_root).map_err(|_| outside(dir))?;
        let (Some(domain), Some(first)) = (apps_root.parent(), apps_root.file_name()) else {
            return Err(outside(apps_root));
        };
        // The data domain is the system's (a mount point the user cannot
        // swap); everything from the apps root down is theirs.
        let mut at = Tree::open_dir(CWD, domain)?;
        let mut parts = vec![first];
        for part in rel.components() {
            let Component::Normal(name) = part else {
                return Err(outside(dir));
            };
            parts.push(name);
        }
        let last = parts.len() - 1;
        let mode = Mode::from_raw_mode(0o750);
        let account = self.run_as().uid();
        for (depth, name) in parts.into_iter().enumerate() {
            match mkdirat(&at, name, mode) {
                Ok(()) | Err(Errno::EXIST) => {}
                Err(e) => return Err(e.into()),
            }
            at = Tree::open_dir(&at, Path::new(name))?;
            let is_data = depth == last && depth > 0;
            let owner = if is_data {
                let inside = self.run_as().container_uid();
                if fstat(&at)?.st_uid == account {
                    Tree::hand_over(&at, account, inside)?;
                }
                inside
            } else {
                account
            };
            fchown(&at, Some(Uid::from_raw(owner)), Some(Gid::from_raw(owner)))?;
            fchmod(&at, mode)?;
            if let Some(daemon) = self.daemon {
                let (uid, perm) = if is_data { (account, 5) } else { (daemon, 1) };
                AccessGrant::new(uid, perm).put_on(&at, 0o750)?;
            }
        }
        Ok(())
    }
}
