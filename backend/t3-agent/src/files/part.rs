//! A file on its way in, written aside and put in place in one step.

use std::cell::Cell;
use std::fs::{File, Permissions};
use std::io::{self, Read as _, Seek as _, Write as _};
use std::os::fd::OwnedFd;
use std::os::unix::fs::{FileExt as _, PermissionsExt as _};
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use losos_t3_core::{Content, Limit, Reading, Stamp};
use rustix::fs::{openat, renameat, unlinkat, AtFlags, Mode, OFlags};
use rustix::io::Errno;

use super::place::Place;
use super::spot::Spot;

/// The folder where files wait until they are whole. It is out of the
/// project, so nobody finds half a file there, and git no stranger.
pub(crate) struct Stage {
    folder: Rc<OwnedFd>,
    count: Cell<u64>,
}

impl Stage {
    pub(crate) fn open(place: &Place) -> io::Result<Self> {
        let stage = Self {
            folder: Rc::new(place.make_own(".cache/losos-t3/parts")?),
            count: Cell::new(0),
        };
        stage.sweep()?;
        Ok(stage)
    }

    /// Remove what a session that was killed left a day ago.
    fn sweep(&self) -> io::Result<()> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        let folder = openat(&*self.folder, ".", flags, Mode::empty())?;
        let old = SystemTime::now() - Duration::from_hours(24);
        for name in Spot::names(&folder)? {
            let left = openat(&folder, name.as_slice(), OFlags::RDONLY, Mode::empty())
                .map(File::from)
                .and_then(|file| rustix::fs::fstat(&file));
            let left = left.map(|stat| {
                SystemTime::UNIX_EPOCH + Duration::from_secs(stat.st_mtime.unsigned_abs())
            });
            if left.is_ok_and(|left| left < old) {
                let _ = unlinkat(&folder, name.as_slice(), AtFlags::empty());
            }
        }
        Ok(())
    }

    /// A new file that will be `size` bytes long, still empty.
    pub(crate) fn part(&self, size: u64) -> io::Result<Part> {
        Part::make(&self.folder, self.next(), size)
    }

    fn next(&self) -> String {
        self.count.set(self.count.get() + 1);
        format!(".losos-t3-{}-{}", std::process::id(), self.count.get())
    }

    /// Put `part` where `spot` is, as `stamp` says. Whoever opens the path
    /// sees the old file or the new one, never a part.
    pub(crate) fn place(&self, mut part: Part, spot: &Spot, stamp: &Stamp) -> io::Result<()> {
        part.dress(stamp)?;
        match part.rename(spot) {
            Err(error) if error.raw_os_error() == Some(Errno::XDEV.raw_os_error()) => {}
            done => return done,
        }
        // The home folder is on another disk: copy it beside its place.
        let folder = Rc::new(spot.folder().try_clone()?);
        let mut beside = Part::make(&folder, self.next(), part.size)?;
        part.file.rewind()?;
        io::copy(&mut part.file, &mut beside.file)?;
        beside.dress(stamp)?;
        beside.rename(spot)
    }
}

/// One file that is not in its place yet. Dropped, it is removed.
pub(crate) struct Part {
    folder: Rc<OwnedFd>,
    name: String,
    file: File,
    /// How long it is to be, and how many of its bytes were given: a size
    /// alone makes nobody read a file of nothing for hours.
    size: u64,
    given: Cell<u64>,
    placed: bool,
}

impl Part {
    fn make(folder: &Rc<OwnedFd>, name: String, size: u64) -> io::Result<Self> {
        let flags = OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
        let file = openat(&**folder, &name, flags, Mode::from(0o600))?;
        Ok(Self {
            folder: Rc::clone(folder),
            name,
            file: file.into(),
            size,
            given: Cell::new(0),
            placed: false,
        })
    }

    /// Begin with what the file holds here now.
    pub(crate) fn begin_as(&mut self, file: File) -> io::Result<()> {
        let copied = io::copy(&mut file.take(self.size), &mut self.file)?;
        self.given.set(copied);
        Ok(())
    }

    /// Write part of it. Not beyond its end.
    pub(crate) fn write(&self, at: u64, bytes: &[u8]) -> io::Result<bool> {
        let length = bytes.len() as u64;
        if at.checked_add(length).is_none_or(|end| end > self.size) {
            return Ok(false);
        }
        self.given.set(self.given.get().saturating_add(length));
        self.file.write_all_at(bytes, at)?;
        Ok(true)
    }

    /// The hashes of what is in it now, unless some of it never came.
    pub(crate) fn content(&mut self) -> io::Result<Option<Content>> {
        if self.given.get() < self.size {
            return Ok(None);
        }
        self.file.rewind()?;
        let mut reading = Reading::default();
        let mut block = Vec::with_capacity(Limit::Block.bytes());
        loop {
            block.clear();
            let most = Limit::Block.bytes() as u64;
            (&self.file).take(most).read_to_end(&mut block)?;
            if block.is_empty() {
                return Ok(Some(reading.end()));
            }
            reading.block(&block);
        }
    }

    fn dress(&mut self, stamp: &Stamp) -> io::Result<()> {
        self.file.flush()?;
        self.file
            .set_permissions(Permissions::from_mode(stamp.mode()))?;
        let changed = stamp.changed().unwrap_or(0);
        let time = Duration::from_nanos(changed.unsigned_abs());
        let time = if changed < 0 {
            SystemTime::UNIX_EPOCH - time
        } else {
            SystemTime::UNIX_EPOCH + time
        };
        self.file.set_modified(time)
    }

    fn rename(&mut self, spot: &Spot) -> io::Result<()> {
        spot.with_leave(|| renameat(&*self.folder, &self.name, spot.folder(), spot.name()))?;
        self.placed = true;
        Ok(())
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        if !self.placed {
            let _ = unlinkat(&*self.folder, &self.name, AtFlags::empty());
        }
    }
}
