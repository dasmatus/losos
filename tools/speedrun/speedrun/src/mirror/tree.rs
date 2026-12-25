//! Git trees, parsed and written in git's own byte form.

use speedrun_core::object::Mode;

use crate::error::{Area, Result};

use super::sha::GitSha;

/// One entry: mode as written, name bytes, SHA-1.
#[derive(losos_fields::Fields)]
#[fields(get(mode, name), copy(sha), parts, build)]
pub(super) struct GitEntry {
    mode: u32,
    name: Vec<u8>,
    sha: GitSha,
}

/// A git tree's entries.
#[derive(losos_fields::Fields)]
#[fields(names(value), get, edit, take, new)]
pub(super) struct GitTree(Vec<GitEntry>);

impl GitEntry {
    /// Git's order: names as bytes, a directory as if it ended in '/'.
    fn sort_key(&self) -> (&[u8], u8) {
        (
            &self.name,
            if self.mode == Mode::Dir.bits() {
                b'/'
            } else {
                0
            },
        )
    }

    fn cmp_git(&self, other: &GitEntry) -> std::cmp::Ordering {
        let (a, a_end) = self.sort_key();
        let (b, b_end) = other.sort_key();
        let common = a.len().min(b.len());
        a[..common].cmp(&b[..common]).then_with(|| {
            let next = |name: &[u8], end: u8| name.get(common).copied().unwrap_or(end);
            next(a, a_end).cmp(&next(b, b_end))
        })
    }
}

impl GitTree {
    pub(super) fn parse(raw: &[u8]) -> Result<GitTree> {
        let bad = || Area::Mirror.fail("malformed git tree");
        let mut out = Vec::new();
        let mut rest = raw;
        while !rest.is_empty() {
            let space = rest.iter().position(|&b| b == b' ').ok_or_else(bad)?;
            let mode = std::str::from_utf8(&rest[..space]).map_err(|_| bad())?;
            let mode = u32::from_str_radix(mode, 8).map_err(|_| bad())?;
            let nul = rest[space..].iter().position(|&b| b == 0).ok_or_else(bad)? + space;
            let sha = rest.get(nul + 1..nul + 21).ok_or_else(bad)?;
            out.push(GitEntry {
                mode,
                name: rest[space + 1..nul].to_vec(),
                sha: GitSha::new(sha.try_into().map_err(|_| bad())?),
            });
            rest = &rest[nul + 21..];
        }
        Ok(GitTree(out))
    }

    /// Sort into git's order and write git's bytes.
    pub(super) fn bytes(&mut self) -> Vec<u8> {
        self.0.sort_by(GitEntry::cmp_git);
        let mut out = Vec::new();
        for e in &self.0 {
            out.extend_from_slice(format!("{:o} ", e.mode).as_bytes());
            out.extend_from_slice(&e.name);
            out.push(0);
            out.extend_from_slice(&e.sha.value());
        }
        out
    }
}
