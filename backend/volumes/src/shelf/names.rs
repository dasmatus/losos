//! The volumes a shelf holds, by name.

use super::Shelf;

impl Shelf {
    /// The names of the volumes with a copy here.
    pub(crate) fn names(&self) -> anyhow::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&self.root)? {
            let file = entry?.file_name();
            let file = file.to_str().unwrap_or_default();
            let name = file.strip_suffix(".volume");
            // One being moved to a new file may have only its note.
            let name = name.or_else(|| file.strip_suffix(".moving"));
            names.extend(name.map(str::to_string));
        }
        names.sort();
        names.dedup();
        Ok(names)
    }
}
