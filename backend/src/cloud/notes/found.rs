//! Search in one person's notes.

use crate::cloud::Cloud;
use losos_cloud_core::notes::Hit;
use losos_cloud_core::notes::NoteKind;
use losos_cloud_core::notes::Search;
use losos_cloud_core::notes::Vault;

/// Search in one person's notes.
pub struct Found;

impl Found {
    /// Lines of the vault's notes that hold every word of `q`, best first: a
    /// note whose name matches, then by how many lines matched.
    pub fn search(cloud: &Cloud, vault: &Vault, owner: &str, query: &str) -> Vec<Hit> {
        let Some(mut search) = Search::of(query) else {
            return Vec::new();
        };
        for note in vault
            .notes()
            .iter()
            .filter(|note| NoteKind::is_read(note.size()))
        {
            let path = cloud.store.disk_path(owner, &vault.path_of(note));
            if let Ok(bytes) = std::fs::read(path) {
                search.read(note.path(), &String::from_utf8_lossy(&bytes));
            }
        }
        search.best()
    }
}
