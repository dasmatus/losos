//! Carrying a plan out, one step at a time, and recording each.

mod files;

use std::fs;
use std::io;

use super::base::Base;
use super::local::Local;
use super::plan::Step;
use super::remote::{Remote, Told};
use super::tree::{Agreed, Here, Stamp, There, Tree};
use crate::problem::Result;

/// What a step came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Outcome {
    Done,
    /// Something moved meanwhile: the next pass sees it anew.
    Again,
    /// Left as it is, and why.
    Skipped(String),
}

/// Everything a step needs.
pub(super) struct Apply<'a> {
    pub(super) local: &'a Local,
    pub(super) remote: &'a Remote,
    pub(super) here: &'a Tree<Here>,
    pub(super) there: &'a Tree<There>,
    pub(super) base: &'a mut Base,
    pub(super) device: &'a str,
}

impl Apply<'_> {
    /// Do `step`. A file that refuses is an outcome; an error is the box or
    /// the disk giving up.
    pub(super) fn step(&mut self, step: &Step) -> Result<Outcome> {
        let done = match step {
            Step::Agree(path) => {
                self.agree(path);
                Ok(Outcome::Done)
            }
            Step::Forget(path) => {
                self.base.forget(path);
                Ok(Outcome::Done)
            }
            Step::FolderHere(path) => self.folder_here(path),
            Step::FolderThere(path) => {
                let told = self.remote.folder(path)?;
                Ok(self.told(path, told, |apply, _| apply.folder_agreed(path)))
            }
            Step::Download(path) => return self.download(path),
            Step::Upload(path, etag) => return self.upload(path, etag.as_deref()),
            Step::Compare(path) => return self.compare(path),
            Step::DeleteHere(path) => self.delete_here(path),
            Step::DeleteThere(path) => {
                let etag = self.there.get(path).map_or("", |there| &*there.etag);
                let told = self.remote.delete(path, etag)?;
                Ok(self.told(path, told, |apply, _| apply.base.forget(path)))
            }
            Step::FolderGoneHere(path) => match fs::remove_dir(self.local.at(path)) {
                Err(error) if error.kind() == io::ErrorKind::DirectoryNotEmpty => {
                    self.base.forget(path);
                    Ok(Outcome::Again)
                }
                other => {
                    self.base.forget(path);
                    other.map(|()| Outcome::Done)
                }
            },
            Step::FolderGoneThere(path) => {
                let told = self.remote.delete_folder(path)?;
                self.base.forget(path);
                Ok(self.told(path, told, |_, _| {}))
            }
        };
        Ok(done.unwrap_or_else(|error| Apply::kept(step, &error)))
    }

    /// The disk said no to one file.
    fn kept(step: &Step, error: &io::Error) -> Outcome {
        tracing::warn!(?step, %error, "a file was left as it is");
        Outcome::Skipped(error.to_string())
    }

    fn told(
        &mut self,
        path: &str,
        told: Told,
        done: impl FnOnce(&mut Self, Option<String>),
    ) -> Outcome {
        match told {
            Told::Done(etag) => {
                done(self, etag);
                Outcome::Done
            }
            Told::Changed => {
                self.base.doubt(path);
                Outcome::Again
            }
            Told::Refused(why) => Outcome::Skipped(why),
        }
    }

    fn agree(&mut self, path: &str) {
        let (Some(here), Some(there)) = (self.here.get(path), self.there.get(path)) else {
            return;
        };
        let stamp = match here {
            Here::File(stamp) => stamp.clone(),
            _ => Stamp::default(),
        };
        let agreed = Agreed {
            folder: there.folder,
            etag: there.etag.clone(),
            stamp,
        };
        self.base.agree(path, agreed);
    }

    /// The folder `path` is on both sides. Its `ETag` is taken from the next
    /// listing, for what goes into it changes it.
    fn folder_agreed(&mut self, path: &str) {
        let agreed = Agreed {
            folder: true,
            ..Agreed::default()
        };
        self.base.agree(path, agreed);
    }

    fn folder_here(&mut self, path: &str) -> io::Result<Outcome> {
        match fs::create_dir(self.local.at(path)) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
            _ => {}
        }
        self.folder_agreed(path);
        Ok(Outcome::Done)
    }

    /// Delete the file the box no longer has, unless it was written since
    /// the look; the box keeps its own copy in the cloud's bin.
    fn delete_here(&mut self, path: &str) -> io::Result<Outcome> {
        if self.local.look(path)?.as_ref() != self.here.get(path) {
            return Ok(Outcome::Again);
        }
        fs::remove_file(self.local.at(path))?;
        self.base.forget(path);
        Ok(Outcome::Done)
    }
}
