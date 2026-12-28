//! Whose files a synced folder has. What one account of a box synced here
//! never goes to another account's cloud.

use std::fs;
use std::path::{Path, PathBuf};

use super::base::Base;
use super::folder::Folder;
use crate::problem::{Problem, Result};
use crate::tr;

impl Base {
    /// Every folder this record knows files of the box in, and whose. Also
    /// one that is not there now: its drive may only be unplugged.
    pub(super) fn folders(&self) -> impl Iterator<Item = (&String, &PathBuf)> {
        let left = self.left().iter();
        std::iter::once((self.user(), self.folder()))
            .chain(self.others())
            .chain(left.map(|(folder, who)| (who, folder)))
            .filter(|(_, folder)| !folder.as_os_str().is_empty())
    }

    /// Whether `at` has files of somebody other than `user`.
    pub(super) fn anothers(&self, at: &Path, user: &str) -> bool {
        self.folders()
            .any(|(who, folder)| who != user && Folder::share(folder, at))
    }

    /// A record in which nothing is agreed on yet, for `user` at `at`. It
    /// still knows where everybody else's files are.
    pub(super) fn turned(&self, url: &str, user: &str, at: &Path) -> Base {
        let current = std::iter::once((self.user(), self.folder())).chain(self.others());
        let known: Vec<_> = current.filter(|(who, _)| !who.is_empty()).collect();
        let mut left = self.left().clone();
        let before = known.iter().filter(|(who, _)| *who == user);
        left.extend(before.map(|(who, folder)| ((*folder).clone(), (*who).clone())));
        left.remove(at);
        Base::default()
            .with_url(url.to_string())
            .with_user(user.to_string())
            .with_folder(at.to_path_buf())
            .with_others(
                known
                    .into_iter()
                    .filter(|(who, _)| *who != user)
                    .map(|(who, folder)| (who.clone(), folder.clone()))
                    .collect(),
            )
            .with_left(left)
    }
}

impl Folder {
    /// This folder, unless it has the files of another account than `user`:
    /// then the one `user` had, or a new one such as `LosOS (eva)`.
    ///
    /// # Errors
    /// When another box has the folder, or the other account syncs now.
    pub fn of_person(&self, user: &str) -> Result<Folder> {
        let base = Base::load(self.state());
        if !base.anothers(self.at(), user) {
            return Ok(self.clone());
        }
        if *base.user() == user {
            return self.moved(base.into_folder()).not_taken();
        }
        // Whoever syncs now still needs the record as it is.
        let _held = self.lock()?;
        let base = Base::load(self.state());
        let own = base.folders().find(|(who, _)| *who == user);
        let own = match own {
            Some((_, at)) => self.moved(at.clone()).not_taken()?,
            None => self.beside(&base, user)?,
        };
        base.turned(base.url(), user, own.at())
            .save(self.state())
            .map_err(|error| Problem::new("losos::sync::folder", error.to_string()))?;
        Ok(own)
    }

    fn moved(&self, at: PathBuf) -> Folder {
        Folder::new(at, self.state().clone())
    }

    /// This folder, unless the record of another box claims it, also when it
    /// is not on the disk now.
    pub(super) fn not_taken(self) -> Result<Folder> {
        let taken = self.other_boxes().into_iter().find_map(|other| {
            let folder = other
                .folders()
                .find(|(_, at)| Folder::share(at, self.at()))?;
            Some(Folder::refused(folder.1, other.url()))
        });
        taken.map_or(Ok(self), Err)
    }

    fn other_boxes(&self) -> Vec<Base> {
        let records = self.state().parent().map(fs::read_dir);
        records
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|other| *other != *self.state())
            .map(|other| Base::load(&other))
            .collect()
    }

    fn refused(folder: &Path, url: &str) -> Problem {
        let folder = folder.display().to_string();
        let said = tr!("tui.sync.taken", folder = folder, url = url);
        Problem::new("losos::sync::folder", said)
    }

    /// A folder for `user` next to this one that nobody has or had. Next to
    /// the folder this one is in, when that is somebody's: in there every
    /// name would be theirs.
    fn beside(&self, base: &Base, user: &str) -> Result<Folder> {
        let boxes = self.other_boxes();
        let somebodys = |place: &Path| {
            let mut known = boxes.iter().chain([base]).flat_map(Base::folders);
            known.any(|(_, folder)| Folder::holds(folder, place))
        };
        let free = |at: &&Path| at.parent().is_some_and(|place| !somebodys(place));
        let near = self.at().ancestors().find(free);
        let near = near.ok_or_else(|| Folder::refused(self.at(), base.url()))?;
        let plain = |letter: char| match letter {
            '-' | '_' => letter,
            _ if letter.is_alphanumeric() => letter,
            _ => '-',
        };
        let login: String = user.chars().map(plain).collect();
        let name = near.file_name().unwrap_or_default().to_string_lossy();
        let mut number = 1;
        loop {
            let folder = self.moved(near.with_file_name(match number {
                1 => format!("{name} ({login})"),
                _ => format!("{name} ({login} {number})"),
            }));
            let known = folder.at().exists() || base.anothers(folder.at(), user);
            if !known && folder.clone().not_taken().is_ok() {
                return Ok(folder);
            }
            number += 1;
        }
    }
}
