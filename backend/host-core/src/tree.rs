//! Git trees written without a working tree.

use alloc::format;
use alloc::string::String;

use anyhow::Context;

/// The entries of a tree for `git mktree -z`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing(String);

impl Listing {
    /// The entries `git ls-tree -z` printed but those named in `replaced`.
    #[must_use]
    pub fn without(printed: &str, replaced: &[&str]) -> Self {
        let mut kept = String::new();
        for entry in printed.split('\0').filter(|entry| !entry.is_empty()) {
            let name = entry.split_once('\t').map_or("", |(_, name)| name);
            if !replaced.contains(&name) {
                kept.push_str(entry);
                kept.push('\0');
            }
        }
        Self(kept)
    }

    /// Add the file `name` with the content of `blob`.
    pub fn add(&mut self, blob: &str, name: &str) {
        for part in ["100644 blob ", blob, "\t", name, "\0"] {
            self.0.push_str(part);
        }
    }

    /// What `git mktree -z` reads.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }

    /// `git update-index --cacheinfo`'s value for one entry `git ls-tree`
    /// printed; `None` when it printed nothing, the file not being there.
    ///
    /// # Errors
    /// When the entry is not `<mode> blob <sha>\t<path>`.
    pub fn cache_info(entry: &str, file: &str) -> anyhow::Result<Option<String>> {
        let Some((meta, _)) = entry.split_once('\t') else {
            return Ok(None);
        };
        let mut meta = meta.split_whitespace();
        let mode = meta.next();
        mode.zip(meta.nth(1))
            .map(|(mode, blob)| Some(format!("{mode},{blob},{file}")))
            .with_context(|| format!("git ls-tree HEAD -- {file}: unexpected output {entry:?}"))
    }
}
