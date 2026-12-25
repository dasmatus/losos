//! Being told by the kernel what changed, folder by folder. What a program
//! did before it wrote a word is in this queue before the word can be read.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::os::fd::AsFd as _;
use std::os::unix::ffi::OsStrExt as _;

use inotify::{EventMask, Inotify, WatchDescriptor, WatchMask};
use losos_t3_core::{FilePath, Wait};
use tokio::net::unix::pipe::Receiver;
use tokio::time::Instant;

use crate::home::Home;

/// What happened to a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Change {
    /// A folder came to be there, with whatever is in it.
    FolderCame,
    /// A folder went away.
    FolderLeft,
    /// Anything else.
    Touched,
}

/// The watched folders.
pub(crate) struct Watch {
    home: Home,
    inotify: Inotify,
    /// The same queue, only to wait on.
    ready: Receiver,
    folders: HashMap<WatchDescriptor, FilePath>,
    descriptors: BTreeMap<FilePath, WatchDescriptor>,
    blind: bool,
    due: Option<Instant>,
}

impl Watch {
    pub(crate) fn new(home: Home) -> io::Result<Self> {
        let inotify = Inotify::init()?;
        let ready = Receiver::from_owned_fd_unchecked(inotify.as_fd().try_clone_to_owned()?)?;
        Ok(Self {
            home,
            inotify,
            ready,
            folders: HashMap::new(),
            descriptors: BTreeMap::new(),
            blind: false,
            due: None,
        })
    }

    /// Watch one folder, not what is below it.
    pub(crate) fn add(&mut self, folder: &FilePath) {
        let mask = WatchMask::MODIFY
            | WatchMask::ATTRIB
            | WatchMask::CLOSE_WRITE
            | WatchMask::CREATE
            | WatchMask::DELETE
            | WatchMask::MOVE
            | WatchMask::ONLYDIR
            | WatchMask::DONT_FOLLOW;
        match self.inotify.watches().add(self.home.place(folder), mask) {
            Ok(descriptor) => {
                self.folders.insert(descriptor.clone(), folder.clone());
                self.descriptors.insert(folder.clone(), descriptor);
            }
            // It is gone again, or something else by now.
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound
                        | io::ErrorKind::NotADirectory
                        | io::ErrorKind::PermissionDenied
                ) => {}
            // The system's limit of watches: every folder is read instead.
            Err(_) => self.blind = true,
        }
    }

    /// The same home, nothing watched yet.
    pub(crate) fn afresh(&self) -> io::Result<Self> {
        Self::new(self.home.clone())
    }

    /// No longer watch a folder and those in it.
    pub(crate) fn remove(&mut self, folder: &FilePath) {
        let gone: Vec<FilePath> = self
            .descriptors
            .range(folder.clone()..)
            .map(|(path, _)| path)
            .take_while(|path| path.bytes().starts_with(folder.bytes()))
            .filter(|path| *path == folder || folder.within(path).is_some())
            .cloned()
            .collect();
        for path in gone {
            if let Some(descriptor) = self.descriptors.remove(&path) {
                self.folders.remove(&descriptor);
                let _ = self.inotify.watches().remove(descriptor);
            }
        }
    }

    /// Everything that happened up to now, or nothing when some of it was
    /// lost and every folder has to be read.
    pub(crate) fn read(&mut self) -> io::Result<Option<Vec<(FilePath, Change)>>> {
        self.due = None;
        let mut changes = Vec::new();
        let mut buffer = vec![0; 65_536];
        loop {
            let events = match self.inotify.read_events(&mut buffer) {
                Ok(events) => events,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            };
            for event in events {
                if event.mask.contains(EventMask::Q_OVERFLOW) {
                    return Ok(None);
                }
                let folder = self.folders.get(&event.wd);
                let Some((folder, name)) = folder.zip(event.name) else {
                    continue;
                };
                if let Ok(path) = folder.child(name.as_bytes()) {
                    changes.push((path, Self::change(event.mask)));
                }
            }
            // More than fits in the kernel's queue came while reading it.
            if changes.len() > 100_000 {
                return Ok(None);
            }
        }
        Ok((!self.blind).then_some(changes))
    }

    fn change(mask: EventMask) -> Change {
        if !mask.contains(EventMask::ISDIR) {
            Change::Touched
        } else if mask.intersects(EventMask::CREATE | EventMask::MOVED_TO) {
            Change::FolderCame
        } else if mask.intersects(EventMask::DELETE | EventMask::MOVED_FROM) {
            Change::FolderLeft
        } else {
            Change::Touched
        }
    }

    /// Return when something changed and has had a moment to come to rest.
    pub(crate) async fn restless(&mut self) {
        loop {
            if let Some(due) = self.due {
                tokio::time::sleep_until(due).await;
                return;
            }
            let waited = self.ready.readable().await;
            // One byte holds no event, so the kernel takes none out of the
            // queue: it says whether there is one.
            let asked = self.ready.try_read(&mut [0]);
            let none = |error: io::Error| error.kind() == io::ErrorKind::WouldBlock;
            if waited.is_ok() && !asked.is_err_and(none) {
                self.due = Some(Instant::now() + Wait::Rest.long());
            }
        }
    }
}
