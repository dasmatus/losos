//! Whose files a synced folder has. What one account of a box synced here
//! never goes to another account's cloud.

use std::path::{Path, PathBuf};

use super::base::Base;
use super::folder::Folder;
use crate::problem::{Problem, Result};

impl Base {
    /// Every folder this record knows files of the box in, and whose.
    pub(super) fn folders(&self) -> impl Iterator<Item = (&String, &PathBuf)> {
        std::iter::once((&self.user, &self.folder))
            .chain(&self.others)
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
        let known = self.folders();
        Base {
            url: url.to_string(),
            user: user.to_string(),
            folder: at.to_path_buf(),
            others: known
                .filter(|(who, _)| !who.is_empty() && *who != user)
                .map(|(who, folder)| (who.clone(), folder.clone()))
                .collect(),
            ..Base::default()
        }
    }
}

impl Folder {
    /// This folder, unless it has the files of another account than `user`:
    /// then the one `user` had, or a new one such as `LosOS (eva)`.
    ///
    /// # Errors
    /// When the record cannot be written.
    pub fn of_person(&self, user: &str) -> Result<Folder> {
        let base = Base::load(&self.state);
        if !base.anothers(&self.at, user) {
            return Ok(self.clone());
        }
        let own = base.folders().find(|(who, _)| *who == user);
        let at = own.map_or_else(|| self.beside(user), |(_, folder)| folder.clone());
        if base.user != user {
            base.turned(&base.url, user, &at)
                .save(&self.state)
                .map_err(|error| Problem::new("losos::sync::folder", error.to_string()))?;
        }
        Ok(Folder {
            at,
            state: self.state.clone(),
        })
    }

    /// A folder for `user` next to this one that does not exist yet.
    fn beside(&self, user: &str) -> PathBuf {
        let plain = |letter: char| match letter {
            '-' | '_' => letter,
            _ if letter.is_alphanumeric() => letter,
            _ => '-',
        };
        let user: String = user.chars().map(plain).collect();
        let name = self.at.file_name().unwrap_or_default().to_string_lossy();
        let named = |number: usize| match number {
            1 => self.at.with_file_name(format!("{name} ({user})")),
            _ => self.at.with_file_name(format!("{name} ({user} {number})")),
        };
        let mut number = 1;
        while named(number).exists() {
            number += 1;
        }
        named(number)
    }
}
