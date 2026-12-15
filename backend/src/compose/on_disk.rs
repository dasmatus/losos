//! Writing a shaped project to disk, as root, beside a user who may race it.
//!
//! The project directory and the app's data folders belong to the app's
//! user, who can swap any part of them for a symlink at any moment. So the
//! project is made in root's own [`super::held_dir`] and renamed into place
//! through a handle on its folder, and every data folder is opened one level
//! at a time without following links.

use super::tree::Tree;
use super::{held_dir, project_dir, Project, COMPOSE_FILE, FILES_DIR, IMAGES_FILE};
use crate::apps::RunAs;
use rustix::fd::OwnedFd;
use rustix::fs::{fchmod, fchown, mkdirat, openat, renameat, Gid, Mode, OFlags, Uid, CWD};
use rustix::io::Errno;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};

/// One app's project on disk, for the user it runs as.
pub struct OnDisk<'a> {
    run_as: RunAs,
    release: &'a str,
}

impl<'a> OnDisk<'a> {
    #[must_use]
    pub fn new(run_as: RunAs, release: &'a str) -> Self {
        Self { run_as, release }
    }

    /// Write the project, hand it to its user, keep root's copy of the unit
    /// text in [`held_dir`] and make the app's data folders.
    ///
    /// # Errors
    /// A sentence naming the step that failed.
    pub fn write(&self, project: &Project, source: Option<&Path>) -> Result<(), String> {
        let io = |what: &str, e: std::io::Error| format!("{what} ({e})");
        let held = PathBuf::from(held_dir(self.release));
        let root = held.parent().map(Path::to_path_buf).unwrap_or_default();
        Self::private_dir(&root).map_err(|e| io("making root's copy", e))?;
        let staged = root.join(format!(".stage-{}", self.release));
        if staged.exists() {
            std::fs::remove_dir_all(&staged).map_err(|e| io("clearing a half-made project", e))?;
        }
        self.fill(&staged, project, source)
            .map_err(|e| io("writing the project", e))?;
        self.keep_held(&held, project)
            .map_err(|e| io("keeping root's copy", e))?;
        Tree::own_tree(&staged, self.run_as.uid())
            .map_err(|e| io("handing the project to its user", e))?;
        self.swap_in(&root)
            .map_err(|e| io("putting the project in place", e))?;
        let apps_root = PathBuf::from(self.run_as.apps_root());
        for d in &project.dirs {
            Self::make_owned(&apps_root, Path::new(d), self.run_as.uid()).map_err(|e| {
                format!(
                    "The app's folder could not be made in the {} side ({e}).",
                    self.run_as.as_str()
                )
            })?;
        }
        Ok(())
    }

    /// The project's files, its scratch folders, `compose.json` and
    /// `images.txt`, in `staged`, which only root can reach.
    fn fill(&self, staged: &Path, project: &Project, source: Option<&Path>) -> std::io::Result<()> {
        let files = staged.join(FILES_DIR);
        std::fs::create_dir_all(&files)?;
        std::fs::set_permissions(staged, std::fs::Permissions::from_mode(0o700))?;
        if let Some(source) = source {
            for rel in Tree::walk(source)? {
                let to = files.join(&rel);
                if let Some(parent) = to.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(source.join(&rel), &to)?;
            }
        }
        for f in &project.files {
            let to = files.join(&f.path);
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&to, &f.bytes)?;
            if f.exec {
                std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o700))?;
            }
        }
        let dir = PathBuf::from(project_dir(self.run_as, self.release));
        for d in &project.scratch {
            let rel = Path::new(d)
                .strip_prefix(&dir)
                .map_err(|_| std::io::Error::other(format!("{d} is outside the project")))?;
            std::fs::create_dir_all(staged.join(rel))?;
        }
        let (compose, images) = Self::unit_text(project);
        std::fs::write(staged.join(COMPOSE_FILE), compose)?;
        std::fs::write(staged.join(IMAGES_FILE), images)
    }

    /// Root's copy, written whole and renamed over the last one.
    fn keep_held(&self, held: &Path, project: &Project) -> std::io::Result<()> {
        let next = held.with_file_name(format!(".next-{}", self.release));
        if next.exists() {
            std::fs::remove_dir_all(&next)?;
        }
        Self::private_dir(&next)?;
        let (compose, images) = Self::unit_text(project);
        std::fs::write(next.join(COMPOSE_FILE), compose)?;
        std::fs::write(next.join(IMAGES_FILE), images)?;
        if held.exists() {
            std::fs::remove_dir_all(held)?;
        }
        std::fs::rename(&next, held)
    }

    /// Move the old project out to root's folder and the staged one in,
    /// through a no-follow handle on the user's `projects` folder.
    fn swap_in(&self, root: &Path) -> std::io::Result<()> {
        let dir = PathBuf::from(project_dir(self.run_as, self.release));
        let (Some(projects), Some(name)) = (dir.parent(), dir.file_name()) else {
            return Err(std::io::Error::other("the project has no folder"));
        };
        let mut at = Self::open_dir(CWD, Path::new("/"))?;
        for part in projects.components().skip(1) {
            at = Self::open_dir(&at, Path::new(part.as_os_str()))?;
        }
        let ours = Self::open_dir(CWD, root)?;
        let old = format!(".old-{}", self.release);
        let _ = std::fs::remove_dir_all(root.join(&old));
        match renameat(&at, name, &ours, &old) {
            Ok(()) => std::fs::remove_dir_all(root.join(&old))?,
            Err(Errno::NOENT) => {}
            Err(e) => return Err(e.into()),
        }
        renameat(&ours, format!(".stage-{}", self.release), &at, name)?;
        Ok(())
    }

    fn unit_text(project: &Project) -> (Vec<u8>, String) {
        let compose = serde_json::to_vec_pretty(&project.compose).unwrap_or_default();
        let images = project.images.iter().fold(String::new(), |mut all, i| {
            all.push_str(i);
            all.push('\n');
            all
        });
        (compose, images)
    }

    fn private_dir(dir: &Path) -> std::io::Result<()> {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
    }

    /// Make `dir` and every level from the apps root down, owned by `uid`,
    /// each opened from the one above without following a link.
    ///
    /// # Errors
    /// A level that is a link, or one that cannot be made or handed over.
    pub fn make_owned(apps_root: &Path, dir: &Path, uid: u32) -> std::io::Result<()> {
        let rel = dir.strip_prefix(apps_root).map_err(|_| {
            std::io::Error::other(format!("{} is outside the apps root", dir.display()))
        })?;
        let (Some(domain), Some(first)) = (apps_root.parent(), apps_root.file_name()) else {
            return Err(std::io::Error::other("the apps root has no parent"));
        };
        // The data domain is the system's (a mount point the user cannot
        // swap); everything from the apps root down is theirs.
        let mut at = Self::open_dir(CWD, domain)?;
        let mut parts = vec![PathBuf::from(first)];
        for part in rel.components() {
            let Component::Normal(name) = part else {
                return Err(std::io::Error::other(format!(
                    "{} is not a plain path",
                    dir.display()
                )));
            };
            parts.push(PathBuf::from(name));
        }
        for name in parts {
            match mkdirat(&at, &name, Mode::from_raw_mode(0o750)) {
                Ok(()) | Err(Errno::EXIST) => {}
                Err(e) => return Err(e.into()),
            }
            at = Self::open_dir(&at, &name)?;
            let id = Some(Uid::from_raw(uid));
            fchown(&at, id, Some(Gid::from_raw(uid)))?;
            fchmod(&at, Mode::from_raw_mode(0o750))?;
        }
        Ok(())
    }

    fn open_dir<Fd: rustix::fd::AsFd>(at: Fd, name: &Path) -> std::io::Result<OwnedFd> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        Ok(openat(at, name, flags, Mode::empty())?)
    }
}
