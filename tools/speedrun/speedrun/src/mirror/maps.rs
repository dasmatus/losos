//! The two-way map between git SHA-1s and speedrun ids, as fanout
//! directories `git/g2s` and `git/s2g`.

use std::fs;
use std::path::{Path, PathBuf};

use speedrun_core::hash::ObjectId;

use crate::error::Result;

use super::atomic::WriteAtomically;
use super::sha::GitSha;

/// Which way a map file points.
#[derive(Clone, Copy)]
enum Direction {
    GitToSpeedrun,
    SpeedrunToGit,
}

impl Direction {
    fn dir(self) -> &'static str {
        match self {
            Direction::GitToSpeedrun => "g2s",
            Direction::SpeedrunToGit => "s2g",
        }
    }
}

pub(super) struct Maps {
    root: PathBuf,
}

impl Maps {
    pub(super) fn new(common: &Path) -> Maps {
        Maps {
            root: common.join("git"),
        }
    }

    fn path(&self, direction: Direction, key: &str) -> PathBuf {
        self.root
            .join(direction.dir())
            .join(&key[..2])
            .join(&key[2..])
    }

    fn read(&self, direction: Direction, key: &str) -> Option<String> {
        let text = fs::read_to_string(self.path(direction, key)).ok()?;
        Some(text.trim().to_string()).filter(|t| !t.is_empty())
    }

    pub(super) fn speedrun_of(&self, sha: GitSha) -> Option<ObjectId> {
        let text = self.read(Direction::GitToSpeedrun, sha.hex().as_str())?;
        ObjectId::from_hex(&text).ok()
    }

    pub(super) fn git_of(&self, id: &ObjectId) -> Option<GitSha> {
        let text = self.read(Direction::SpeedrunToGit, &id.to_hex())?;
        GitSha::parse(&text).ok()
    }

    pub(super) fn put(&self, sha: GitSha, id: &ObjectId) -> Result<()> {
        let hex = id.to_hex();
        let git = sha.hex();
        self.path(Direction::GitToSpeedrun, git.as_str())
            .write_atomically(hex.as_bytes())?;
        self.path(Direction::SpeedrunToGit, &hex)
            .write_atomically(git.as_str().as_bytes())
    }
}
