//! The steps that move what is in a file.

use super::super::tree::There;
use std::fs;
use std::io;

use super::{Apply, Outcome};
use crate::problem::{Problem, Result};
use crate::sync::local::Local;
use crate::sync::names::Name;
use crate::sync::remote::Told;
use crate::sync::tree::{Agreed, Here, Path, Stamp};

impl Apply<'_> {
    pub(super) fn download(&mut self, path: &str) -> Result<Outcome> {
        let part = self.local.part(path);
        let told = match self.remote.download(path, &part) {
            Ok(told) => told,
            Err(problem) => {
                let _ = fs::remove_file(&part);
                return Err(problem);
            }
        };
        let told = self.whole(path, told)?;
        let seen = self.here.get(path).cloned();
        let etag = match told {
            Told::Done(etag) => etag,
            other => {
                let _ = fs::remove_file(&part);
                return Ok(self.told(path, other, |_, _| {}));
            }
        };
        let modified = self.there.get(path).map_or(0, There::modified);
        Ok(
            match self.local.settle(&part, path, modified, seen.as_ref()) {
                Ok(Some(stamp)) => {
                    self.file_agreed(path, etag, stamp);
                    Outcome::Done
                }
                Ok(None) => Outcome::Again,
                Err(error) => {
                    let _ = fs::remove_file(&part);
                    Outcome::Skipped(error.to_string())
                }
            },
        )
    }

    /// A download shorter than the box said is not one.
    fn whole(&self, path: &str, told: Told) -> Result<Told> {
        let (Told::Done(etag), Some(there)) = (&told, self.there.get(path)) else {
            return Ok(told);
        };
        let length = fs::metadata(self.local.part(path))
            .map_err(|error| Problem::new("losos::sync::folder", error.to_string()))?
            .len();
        let same = etag.as_ref().is_none_or(|etag| *etag == *there.etag());
        if !same || (length != there.size() && !there.etag().is_empty()) {
            return Ok(Told::Changed);
        }
        Ok(told)
    }

    fn file_agreed(&mut self, path: &str, etag: Option<String>, stamp: Stamp) {
        let known = self.there.get(path).map(|there| there.etag().clone());
        let agreed = Agreed::build()
            .folder(false)
            .etag(etag.or(known).unwrap_or_default())
            .stamp(stamp)
            .done();
        self.base.agree(path, agreed);
    }

    pub(super) fn upload(&mut self, path: &str, over: Option<&str>) -> Result<Outcome> {
        let Some(Here::File(stamp)) = self.here.get(path).cloned() else {
            return Ok(Outcome::Again);
        };
        let mut file = match fs::File::open(self.local.at(path)) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Outcome::Again),
            Err(error) => return Ok(Outcome::Skipped(error.to_string())),
        };
        let modified = Local::seconds(&stamp);
        let told = self
            .remote
            .upload(path, (stamp.size(), &mut file), modified, over)?;
        // Written while it was sent: this version is on the box, and the
        // stamp from before makes the next pass send the newer one.
        Ok(self.told(path, told, |apply, etag| {
            apply.file_agreed(path, etag, stamp);
        }))
    }

    /// Both sides have something of their own at `path`. The same content is
    /// simply agreed on; otherwise the one here gets a name of its own.
    pub(super) fn compare(&mut self, path: &str) -> Result<Outcome> {
        let there = self.there.get(path).cloned().unwrap_or_default();
        if let Some(Here::File(stamp)) = self.here.get(path) {
            let same_size = !there.folder() && there.size() == stamp.size();
            let same = match there.sha1() {
                Some(sum) => same_size && self.sum(path)? == *sum,
                None => same_size && self.same_as_there(path)?,
            };
            if same {
                self.agree(path);
                return Ok(Outcome::Done);
            }
        }
        let when = chrono::Local::now().format("%Y-%m-%d %H.%M").to_string();
        let second = match self.free(path, &when) {
            Ok(second) => second,
            Err(error) => return Ok(Outcome::Skipped(error.to_string())),
        };
        if let Err(error) = fs::rename(self.local.at(path), self.local.at(&second)) {
            return Ok(Outcome::Skipped(error.to_string()));
        }
        self.base.forget(path);
        self.base.doubt(path);
        Ok(Outcome::Again)
    }

    /// The name for the copy of `when`, numbered when it is taken.
    fn free(&self, path: &str, when: &str) -> io::Result<String> {
        let mut second = Name::second(path, self.device, when);
        let mut number = 1;
        while self.local.look(&second)?.is_some() || self.there.contains_key(&second) {
            number += 1;
            second = Name::second(path, self.device, &format!("{when} {number}"));
        }
        Ok(second)
    }

    fn sum(&self, path: &str) -> Result<String> {
        self.local
            .sha1(path)
            .map_err(|error| Problem::new("losos::sync::folder", error.to_string()))
    }

    /// The box keeps no checksum of a file it found on its own disk, so the
    /// file is fetched to compare it.
    fn same_as_there(&self, path: &str) -> Result<bool> {
        let part = self.local.part(path);
        let told = self.remote.download(path, &part);
        let theirs = Path::parent(path).map_or_else(
            || Name::part(path),
            |parent| format!("{parent}/{}", Name::part(path)),
        );
        let same = match told {
            Ok(Told::Done(_)) => self.sum(&theirs).and_then(|sum| Ok(sum == self.sum(path)?)),
            Ok(_) => Ok(false),
            Err(problem) => Err(problem),
        };
        let _ = fs::remove_file(&part);
        same
    }
}
