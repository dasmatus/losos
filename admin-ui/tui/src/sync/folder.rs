//! Where a synced folder and its record are.

use std::collections::HashMap;
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::base::Base;
use super::status::{Stage, Status};
use crate::problem::{Problem, Result};
use crate::tr;

/// The folder synced with one box.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, with(at), new)]
pub struct Folder {
    /// What the person sees: `~/LosOS`.
    at: PathBuf,
    /// The record of it.
    state: PathBuf,
}

/// A folder held for this process alone, until this is dropped.
#[derive(Debug, losos_fields::Fields)]
#[fields(names(value), get)]
pub struct Held(File);

impl Drop for Held {
    /// Closing is not enough: a program another thread is starting has a copy
    /// of the file until it runs, and the lock would last as long as that.
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

impl Folder {
    /// The folder for the box at `url`: `wanted`, else the one synced last
    /// time, else `~/LosOS`.
    ///
    /// # Errors
    /// Without a home folder, or when another box has the folder.
    pub fn of(url: &str, env: &HashMap<String, String>, wanted: Option<&Path>) -> Result<Folder> {
        let var = |name: &str| env.get(name).filter(|value| !value.is_empty());
        let home = var("HOME")
            .or_else(|| var("USERPROFILE"))
            .map(PathBuf::from)
            .ok_or_else(|| Problem::new("losos::sync::folder", tr!("tui.sync.noHome")))?;
        let records = var("XDG_STATE_HOME")
            .or_else(|| var("LOCALAPPDATA"))
            .map_or_else(|| home.join(".local/state"), PathBuf::from)
            .join("losos/sync");
        Folder::within(&records, url, wanted, &home.join("LosOS"))
    }

    /// The same with the records in `records`, and `usual` for a box that
    /// was never synced.
    ///
    /// # Errors
    /// When another box has the folder.
    pub fn within(
        records: &Path,
        url: &str,
        wanted: Option<&Path>,
        usual: &Path,
    ) -> Result<Folder> {
        let state = records.join(&hex::encode(Sha256::digest(url))[..16]);
        let last = Base::load(&state).into_folder();
        let at = match wanted {
            Some(wanted) => std::path::absolute(wanted)
                .map_err(|error| Problem::new("losos::sync::folder", error.to_string()))?,
            None if last.as_os_str().is_empty() => usual.to_path_buf(),
            None => last,
        };
        Folder { at, state }.not_taken()
    }

    /// Whether one folder is the other or is in it, whatever links lead
    /// there.
    pub(super) fn share(one: &Path, other: &Path) -> bool {
        Folder::holds(one, other) || Folder::holds(other, one)
    }

    /// Whether `inner` is `outer` or is in it, whatever links lead there.
    pub(super) fn holds(outer: &Path, inner: &Path) -> bool {
        Folder::real(inner).starts_with(Folder::real(outer))
    }

    /// `path` without links, as far as it exists.
    fn real(path: &Path) -> PathBuf {
        let found = path.ancestors().find_map(|above| {
            let real = fs::canonicalize(above).ok()?;
            Some(real.join(path.strip_prefix(above).ok()?))
        });
        found.unwrap_or_else(|| path.to_path_buf())
    }

    /// Forget what both sides agreed on, but not whose files these are: the
    /// next pass compares every file and deletes none.
    ///
    /// # Errors
    /// When the record cannot be written.
    pub fn forget(&self) -> Result<()> {
        let base = Base::load(&self.state);
        base.turned(base.url(), base.user(), base.folder())
            .save(&self.state)
            .map_err(|error| Problem::new("losos::sync::folder", error.to_string()))
    }

    /// Whether the person wants it synced; no answer yet is a no.
    #[must_use]
    pub fn wanted(&self) -> bool {
        self.state.join("wanted").exists()
    }

    /// The person's last yes, which differs from the one before.
    #[must_use]
    pub fn wish(&self) -> Option<String> {
        fs::read_to_string(self.state.join("wanted")).ok()
    }

    /// Say whether to sync it. Whatever syncs it now stops at a no.
    ///
    /// # Errors
    /// When the record cannot be written.
    pub fn want(&self, on: bool) -> Result<()> {
        let mark = self.state.join("wanted");
        // Turned on is not paused, whatever it was before.
        self.pause(false)?;
        let done = if on {
            fs::create_dir_all(&self.state)
                // What stopped it last time is no longer how it is doing.
                .and_then(|()| {
                    Status::default()
                        .with_stage(Stage::Syncing)
                        .with_folder(self.at.display().to_string())
                        .save(&self.state)
                })
                .and_then(|()| fs::write(mark, format!("{:016x}", rand::random::<u64>())))
        } else {
            Folder::gone(fs::remove_file(mark))
        };
        done.map_err(|error| Problem::new("losos::sync::folder", error.to_string()))
    }

    /// How syncing it is doing, off unless it is wanted.
    #[must_use]
    pub fn status(&self) -> Status {
        if self.wanted() {
            let last = Status::load(&self.state);
            // Said even before whatever syncs it has heard of the pause.
            if self.paused() {
                return last.with_stage(Stage::Paused).with_detail(None);
            }
            last
        } else {
            Status::default().with_folder(self.at.display().to_string())
        }
    }

    /// Hold the folder for this process alone, until the answer is dropped.
    ///
    /// # Errors
    /// When another `losos sync` has it, or the lock cannot be made.
    pub fn lock(&self) -> Result<Held> {
        let refused =
            |error: std::io::Error| Problem::new("losos::sync::folder", error.to_string());
        fs::create_dir_all(&self.state).map_err(refused)?;
        let file = File::create(self.state.join("lock")).map_err(refused)?;
        match file.try_lock() {
            Ok(()) => Ok(Held(file)),
            Err(TryLockError::WouldBlock) => Err(Problem::new(
                "losos::sync::running",
                tr!("tui.sync.running"),
            )),
            Err(TryLockError::Error(error)) => Err(refused(error)),
        }
    }
}
