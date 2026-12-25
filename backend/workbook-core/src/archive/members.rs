//! The members of a `.sheets` archive, each checked before it is kept.

use super::limits::ArchiveLimit;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The members read so far, and how many entries the archive had.
#[derive(Default)]
pub struct Members {
    count: usize,
    kept: BTreeMap<String, Vec<u8>>,
}

impl Members {
    /// Counts one entry, before anything of it is read.
    /// # Errors
    /// When there are too many.
    pub fn enter(&mut self) -> Result<(), String> {
        self.count += 1;
        if self.count > ArchiveLimit::Entries as usize {
            return Err("too many archive entries".to_string());
        }
        Ok(())
    }

    /// Checks an entry by its header: its name, its kind and its size.
    /// # Errors
    /// When it is not one of the three members, or not a file of a fair size.
    pub fn check(name: &str, regular: bool, size: u64) -> Result<(), String> {
        Self::safe(name)?;
        if !regular {
            return Err(format!("archive member {name} is not a regular file"));
        }
        if size > ArchiveLimit::Entry as u64 {
            return Err(format!("archive member {name} is too large"));
        }
        Ok(())
    }

    /// Keeps an entry whose data is as long as its header said.
    /// # Errors
    /// When it is not.
    pub fn keep(&mut self, name: String, size: u64, data: Vec<u8>) -> Result<(), String> {
        if data.len() as u64 != size {
            return Err(format!("archive member {name} changed length"));
        }
        self.kept.insert(name, data);
        Ok(())
    }

    /// One member's bytes.
    /// # Errors
    /// When the archive does not have it.
    pub fn get(&self, name: &str) -> Result<&[u8], String> {
        self.kept
            .get(name)
            .map(Vec::as_slice)
            .ok_or_else(|| format!("no {name} in the archive"))
    }

    /// Rejects archive paths that try to leave the target directory or name
    /// anything outside the three members. Checked even though the allowlist
    /// alone would catch them: the two rules should not depend on each other.
    fn safe(name: &str) -> Result<&str, String> {
        // tar writers may prefix a plain member with "./"; that is the same
        // file, but an absolute path or a parent component never is.
        let name = name.strip_prefix("./").unwrap_or(name);
        if name.starts_with(['/', '\\'])
            || name.contains('\0')
            || name.split('/').any(|part| part == "..")
        {
            return Err(format!("unsafe archive member {name:?}"));
        }
        match name {
            "manifest.json" | "workbook.db" | "document.mdx" => Ok(name),
            _ => Err(format!("unexpected archive member {name:?}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Members;
    use alloc::vec::Vec;

    #[test]
    fn only_the_three_members_pass() {
        assert_eq!(Members::safe("./workbook.db"), Ok("workbook.db"));
        for name in ["/workbook.db", "\\a", "a/../workbook.db", "..", "a\0"] {
            assert!(Members::safe(name).unwrap_err().starts_with("unsafe"));
        }
        for name in ["other", "a..b", "document.mdx/x"] {
            assert!(Members::safe(name).unwrap_err().starts_with("unexpected"));
        }
    }

    #[test]
    fn entries_are_counted_and_measured() {
        assert!(Members::check("workbook.db", false, 1).is_err());
        assert!(Members::check("workbook.db", true, 64 << 20).is_ok());
        assert!(Members::check("workbook.db", true, (64 << 20) + 1).is_err());
        let mut members = Members::default();
        for _ in 0..16 {
            members.enter().unwrap();
        }
        assert!(members.enter().is_err());
        assert!(members.keep("workbook.db".into(), 1, Vec::new()).is_err());
        members.keep("workbook.db".into(), 0, Vec::new()).unwrap();
        assert_eq!(members.get("workbook.db"), Ok(&[][..]));
        assert_eq!(
            members.get("manifest.json").unwrap_err(),
            "no manifest.json in the archive"
        );
    }
}
