//! Paths inside a package: which are safe, and where a relative one leads.

use crate::file_name::FileName;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// The checks on an entry's path.
pub(super) struct PartPath;

impl PartPath {
    pub(super) fn safe(path: &str) -> bool {
        !path.starts_with('/')
            && !path.contains('\\')
            && !path.split('/').any(|part| part == ".." || part.is_empty())
    }

    pub(super) fn safe_basename(name: &str) -> bool {
        !name.is_empty()
            && FileName::valid(name)
            && !name.contains("..")
            && !name.contains('/')
            && !name.contains('\\')
    }

    pub(super) fn is_xml(path: &str) -> bool {
        FileName::path_extension(path).is_some_and(|ext| ext.eq_ignore_ascii_case("xml"))
    }

    /// `prefix`, digits only, then `suffix`.
    pub(super) fn numbered(path: &str, prefix: &str, suffix: &str) -> bool {
        path.starts_with(prefix)
            && path.ends_with(suffix)
            && Self::safe(path)
            && path[prefix.len()..path.len() - suffix.len()]
                .chars()
                .all(|digit| digit.is_ascii_digit())
    }

    /// The relationships part of the part at `path`.
    pub(super) fn relations(path: &str) -> String {
        let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
        format!("{dir}/_rels/{file}.rels")
    }

    /// Where `target` leads from the folder `base`, or `None` when it leaves
    /// the package.
    pub(super) fn resolve(base: &str, target: &str) -> Option<String> {
        if target.contains('\\') {
            return None;
        }
        let mut parts: Vec<&str> = if target.starts_with('/') {
            Vec::new()
        } else {
            base.split('/').filter(|part| !part.is_empty()).collect()
        };
        for part in target.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                part => parts.push(part),
            }
        }
        Some(parts.join("/"))
    }
}
