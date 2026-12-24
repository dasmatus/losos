//! A job's folder as the runner reaches it. The job writes there too, so a
//! path the runner follows could be a link it planted to the box's own
//! data. Every path here is resolved by the kernel beneath the folder, and
//! a symbolic link anywhere on the way is refused, not followed.

use super::sandbox::Dirs;
use rustix::fs::{Mode, OFlags, ResolveFlags};
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::path::{Component, Path, PathBuf};

mod tree;
mod unpack;
pub use tree::{Kind, Packing};

/// A folder the job can write to, which the runner reads and writes.
#[derive(Clone, Debug)]
pub struct Beneath {
    root: PathBuf,
}

/// What a file is opened for.
enum Open {
    Read,
    Write,
}

impl Open {
    fn flags(&self) -> OFlags {
        match self {
            Open::Read => OFlags::RDONLY | OFlags::CLOEXEC,
            Open::Write => OFlags::WRONLY | OFlags::CREATE | OFlags::TRUNC | OFlags::CLOEXEC,
        }
    }

    /// openat2 refuses a mode unless it creates the file.
    fn mode(&self) -> Mode {
        match self {
            Open::Read => Mode::empty(),
            Open::Write => Mode::from_raw_mode(0o666),
        }
    }
}

impl Dirs {
    /// The job's whole folder: the agent's, the workspace and the rest.
    pub(crate) fn beneath(&self) -> Beneath {
        Beneath::new(&self.root)
    }
}

impl Beneath {
    pub(crate) fn new(root: &Path) -> Beneath {
        Beneath {
            root: root.to_path_buf(),
        }
    }

    fn resolve() -> ResolveFlags {
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS
    }

    /// The folder itself, which the runner made and the job cannot replace.
    fn root(&self) -> io::Result<OwnedFd> {
        let flags = OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::RDONLY | OFlags::CLOEXEC;
        Ok(rustix::fs::open(&self.root, flags, Mode::empty())?)
    }

    /// `path` as a name inside the folder, or an error when it is not one.
    fn inside<'a>(&self, path: &'a Path) -> io::Result<&'a Path> {
        let rel = path.strip_prefix(&self.root).unwrap_or(path);
        let plain = rel.components().all(|c| matches!(c, Component::Normal(_)));
        if rel.is_absolute() || !plain || rel.as_os_str().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} is not inside {}", path.display(), self.root.display()),
            ));
        }
        Ok(rel)
    }

    fn open(&self, path: &Path, how: &Open) -> io::Result<File> {
        let rel = self.inside(path)?;
        let fd = rustix::fs::openat2(self.root()?, rel, how.flags(), how.mode(), Self::resolve())?;
        Ok(File::from(fd))
    }

    /// A file to read, for a log followed as it grows.
    pub(crate) fn file(&self, path: &Path) -> io::Result<File> {
        self.open(path, &Open::Read)
    }

    pub(crate) fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.file(path)?.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    pub(crate) fn read_to_string(&self, path: &Path) -> io::Result<String> {
        String::from_utf8(self.read(path)?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    pub(crate) fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.open(path, &Open::Write)?.write_all(bytes)
    }

    /// Remove the folder `path` and all in it, without following a link on
    /// the way there or below it.
    pub(crate) fn remove_dir_all(&self, path: &Path) -> io::Result<()> {
        let at = self.root.join(self.inside(path)?);
        let (Some(parent), Some(name)) = (at.parent(), at.file_name()) else {
            return Err(io::ErrorKind::InvalidInput.into());
        };
        let parent = self.folder(parent)?;
        let held = PathBuf::from(format!("/proc/self/fd/{}", parent.as_raw_fd()));
        std::fs::remove_dir_all(held.join(name))
    }

    /// Make `path` and the folders before it, one name at a time, each
    /// opened without following a link, so none of them can lead outside.
    pub(crate) fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        let mut at = self.root()?;
        if path == self.root {
            return Ok(());
        }
        for name in self.inside(path)?.components() {
            match rustix::fs::mkdirat(&at, name.as_os_str(), Mode::from_raw_mode(0o755)) {
                Ok(()) | Err(rustix::io::Errno::EXIST) => {}
                Err(e) => return Err(e.into()),
            }
            let flags = OFlags::DIRECTORY | OFlags::RDONLY | OFlags::CLOEXEC;
            at = rustix::fs::openat2(&at, name.as_os_str(), flags, Mode::empty(), Self::resolve())?;
        }
        Ok(())
    }

    pub(crate) fn set_mode(&self, path: &Path, mode: u32) -> io::Result<()> {
        let fd = self.file(path)?;
        Ok(rustix::fs::fchmod(&fd, Mode::from_raw_mode(mode))?)
    }
}

#[cfg(test)]
mod tests {
    use super::Beneath;
    use std::os::unix::fs::symlink;

    /// A job plants links to the box's data; the runner follows none.
    #[test]
    fn a_planted_link_leads_nowhere() {
        let root = std::env::temp_dir().join(format!("losos-beneath-{}", std::process::id()));
        let outside = root.join("outside");
        let job = root.join("job");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::create_dir_all(job.join("steps")).unwrap();
        std::fs::write(outside.join("mail"), "secret").unwrap();
        symlink(outside.join("mail"), job.join("steps/log")).unwrap();
        symlink(&outside, job.join("away")).unwrap();
        let b = Beneath::new(&job);

        assert!(b.read(&job.join("steps/log")).is_err());
        assert!(b.write(&job.join("steps/log"), b"").is_err());
        assert!(b.set_mode(&job.join("steps/log"), 0o777).is_err());
        assert!(b.write(&job.join("away/done"), b"").is_err());
        assert!(b.create_dir_all(&job.join("away/steps/1")).is_err());
        assert!(b.read(&job.join("../outside/mail")).is_err());
        assert!(b.read(&outside.join("mail")).is_err());
        assert_eq!(
            std::fs::read_to_string(outside.join("mail")).unwrap(),
            "secret"
        );
        assert!(b.remove_dir_all(&outside).is_err());
        std::fs::create_dir_all(outside.join("kept")).unwrap();
        assert!(b.remove_dir_all(&job.join("away/kept")).is_err());
        let _ = b.remove_dir_all(&job.join("away"));
        assert!(outside.join("kept").exists() && outside.join("mail").exists());
        assert!(!outside.join("done").exists() && !outside.join("steps").exists());

        b.create_dir_all(&job.join("steps/2")).unwrap();
        b.write(&job.join("steps/2/run.sh"), b"true\n").unwrap();
        b.set_mode(&job.join("steps/2"), 0o777).unwrap();
        assert_eq!(
            b.read_to_string(&job.join("steps/2/run.sh")).unwrap(),
            "true\n"
        );
        b.remove_dir_all(&job.join("steps/2")).unwrap();
        assert!(!job.join("steps/2").exists());
        let _ = std::fs::remove_dir_all(root);
    }
}
