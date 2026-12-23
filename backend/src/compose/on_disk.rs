//! Writing an app's stack to disk, as root.
//!
//! What a stack is deployed from is root's, in [`super::STACKS_ROOT`]. The
//! app's data is in the account's home, where any part can become a symlink
//! at any moment, so each level is opened in turn without following links.

use super::{held_dir, project_dir, AccessList, Project, Shipped, Stack, Tree};
use crate::apps::RunAs;
use rustix::fs::{fchmod, fchown, fstat, mkdirat, Gid, Mode, Uid, CWD};
use rustix::io::Errno;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};

/// One app's stack on disk, for the account it runs as.
pub struct OnDisk<'a> {
    run_as: RunAs,
    release: &'a str,
    /// The uid of `docker-<account>`, which gets search down to the data.
    daemon: Option<u32>,
}

impl<'a> OnDisk<'a> {
    #[must_use]
    pub fn new(run_as: RunAs, release: &'a str, daemon: Option<u32>) -> Self {
        Self {
            run_as,
            release,
            daemon,
        }
    }

    /// Write the stack for the deploy script, lay out the files it mounts
    /// and make the app's data folders.
    ///
    /// # Errors
    /// A sentence naming the step that failed.
    pub fn write(
        &self,
        project: &Project,
        stack: &Stack,
        source: Option<&Path>,
    ) -> Result<(), String> {
        self.keep_held(project, stack)
            .map_err(|e| format!("The app's stack could not be written ({e})."))?;
        self.lay_out(project, stack, source)
            .map_err(|e| format!("The app's files could not be laid out ({e})."))?;
        for dir in &project.dirs {
            self.make_data(Path::new(dir)).map_err(|e| {
                format!(
                    "The app's folder could not be made in the {} side ({e}).",
                    self.run_as.as_str()
                )
            })?;
        }
        Ok(())
    }

    /// What the deploy script reads: `stack.json` and its secrets and
    /// configs, `archives.txt` to load and `images.txt` to have.
    fn keep_held(&self, project: &Project, stack: &Stack) -> std::io::Result<()> {
        let held = PathBuf::from(held_dir(self.release));
        if held.exists() {
            std::fs::remove_dir_all(&held)?;
        }
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&held)?;
        let lines = |all: Vec<String>| {
            all.iter()
                .fold(String::new(), |text, one| text + one + "\n")
        };
        let wanted = stack.images.iter().map(|(image, platform)| {
            format!("{image} {}", platform.as_deref().unwrap_or_default())
        });
        std::fs::write(held.join("images.txt"), lines(wanted.collect()))?;
        std::fs::write(held.join("archives.txt"), lines(project.images.clone()))?;
        for (name, bytes) in &stack.shares {
            std::fs::write(held.join(name), bytes)?;
        }
        std::fs::write(
            held.join("stack.json"),
            serde_json::to_vec_pretty(&stack.doc)?,
        )
    }

    /// The mounted files, in a folder named by what they hold and owned by
    /// the container's user. One already there is left as it is.
    fn lay_out(
        &self,
        project: &Project,
        stack: &Stack,
        source: Option<&Path>,
    ) -> std::io::Result<()> {
        let (Some(version), Some(source)) = (&stack.version, source) else {
            return Ok(());
        };
        let home = PathBuf::from(project_dir(self.run_as, self.release));
        // Search only: a path no one else can list, down to files that are
        // the container's alone.
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o711)
            .create(&home)?;
        let place = home.join(version);
        if place.exists() {
            return Ok(());
        }
        let staged = home.join(".next");
        if staged.exists() {
            std::fs::remove_dir_all(&staged)?;
        }
        std::fs::create_dir(&staged)?;
        for file in Shipped::new(Some(source)).under(&project.mounted)? {
            let to = staged.join(&file);
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // A file from the Nix store is read-only, its copy too.
            std::fs::copy(source.join(&file), &to)?;
            let runs = std::fs::metadata(&to)?.permissions().mode() & 0o100;
            std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o600 | runs))?;
        }
        Tree::own_tree(&staged, self.run_as.container_uid())?;
        std::fs::rename(&staged, &place)
    }

    /// Make the data folder `dir` and every level above it from the
    /// account's home down.
    fn make_data(&self, dir: &Path) -> std::io::Result<()> {
        let apps_root = PathBuf::from(self.run_as.apps_root());
        let home = PathBuf::from("/home").join(self.run_as.as_str());
        if let Some(daemon) = self.daemon {
            let mut at = Tree::open_dir(CWD, &home)?;
            AccessList::grant(&at, fstat(&at)?.st_mode, daemon, 1)?;
            at = Tree::open_dir(&at, Path::new("data"))?;
            AccessList::grant(&at, fstat(&at)?.st_mode, daemon, 1)?;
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
        let account = self.run_as.uid();
        for (depth, name) in parts.into_iter().enumerate() {
            match mkdirat(&at, name, mode) {
                Ok(()) | Err(Errno::EXIST) => {}
                Err(e) => return Err(e.into()),
            }
            at = Tree::open_dir(&at, Path::new(name))?;
            let is_data = depth == last && depth > 0;
            let owner = if is_data {
                let inside = self.run_as.container_uid();
                if fstat(&at)?.st_uid == account {
                    Tree::hand_over(&at, account, inside)?;
                }
                inside
            } else {
                account
            };
            fchown(&at, Some(Uid::from_raw(owner)), Some(Gid::from_raw(owner)))?;
            fchmod(&at, mode)?;
            match self.daemon {
                Some(_) if is_data => AccessList::grant(&at, 0o750, account, 5)?,
                Some(daemon) => AccessList::grant(&at, 0o750, daemon, 1)?,
                None => {}
            }
        }
        Ok(())
    }
}
