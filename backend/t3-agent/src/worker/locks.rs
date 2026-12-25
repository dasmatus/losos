//! Several sessions on one machine may share a folder.

use std::fs::{create_dir_all, File};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io;
use std::path::PathBuf;

use losos_t3_core::{FilePath, Wait};
use rustix::fs::{flock, FlockOperation};
use rustix::io::Errno;
use tokio::time::{sleep, Instant};

use crate::home::Home;

/// Locks on the folders of a session, for as long as it runs. The first one
/// in a folder makes it like the edge's; the others wait until it has.
pub(crate) struct Locks {
    folder: PathBuf,
    held: Vec<File>,
}

impl Locks {
    pub(crate) fn new(home: &Home) -> io::Result<Self> {
        let folder = home.at().join(".cache/losos-t3/open");
        create_dir_all(&folder)?;
        Ok(Self {
            folder,
            held: Vec::new(),
        })
    }

    /// Lock a folder and say whether another session has it open.
    pub(crate) async fn open(&mut self, folder: &FilePath) -> io::Result<bool> {
        let mut hash = DefaultHasher::new();
        folder.hash(&mut hash);
        let name = self.folder.join(format!("{:016x}", hash.finish()));
        let file = File::options().create(true).append(true).open(name)?;
        let mut shared = false;
        let since = Instant::now();
        loop {
            let kind = if shared {
                FlockOperation::NonBlockingLockShared
            } else {
                FlockOperation::NonBlockingLockExclusive
            };
            match flock(&file, kind) {
                Ok(()) => break,
                Err(Errno::WOULDBLOCK) => shared = true,
                Err(error) => return Err(error.into()),
            }
            // Longer than this the edge would give this session up.
            if since.elapsed() > Wait::Lost.long() / 2 {
                break;
            }
            sleep(Wait::Rest.long() / 10).await;
        }
        self.held.push(file);
        Ok(shared)
    }

    /// The folders are like the edge's: let the others in.
    pub(crate) fn settle(&self) -> io::Result<()> {
        for file in &self.held {
            flock(file, FlockOperation::NonBlockingLockShared)?;
        }
        Ok(())
    }
}
