//! Which files a line of `CODEOWNERS` is about. `*` and `?` stay inside one
//! folder, `**` crosses folders, a pattern with a `/` before its end starts
//! at the top, and a folder's name covers what is in it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Pattern {
    parts: Vec<String>,
    /// It ended in `/`: only what is inside such a folder.
    folder: bool,
}

impl Pattern {
    /// The words of a line; `\ ` is a space inside one.
    pub(super) fn words(line: &str) -> Vec<String> {
        let mut words = Vec::new();
        let mut word = String::new();
        let mut chars = line.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\\' && chars.next_if_eq(&' ').is_some() {
                word.push(' ');
            } else if !ch.is_whitespace() {
                word.push(ch);
            } else if !word.is_empty() {
                words.push(core::mem::take(&mut word));
            }
        }
        if !word.is_empty() {
            words.push(word);
        }
        words
    }

    /// `None` for `!` and `[a-z]`, which GitHub does not take either.
    pub(super) fn read(word: &str) -> Option<Pattern> {
        if word.starts_with('!') || word.contains('[') {
            return None;
        }
        let folder = word.ends_with('/');
        let inner = word.trim_end_matches('/');
        let mut parts: Vec<String> = Vec::new();
        if !inner.contains('/') {
            parts.push("**".to_string());
        }
        parts.extend(
            inner
                .split('/')
                .filter(|part| !part.is_empty())
                .map(String::from),
        );
        Some(Pattern { parts, folder })
    }

    pub(super) fn matches(&self, path: &str) -> bool {
        let path: Vec<&str> = path.split('/').collect();
        if !self.folder && self.covers(&path) {
            return true;
        }
        // `docs/*` is the files of docs and not those of its folders.
        let whole = self.folder || self.parts.last().is_none_or(|last| last != "*");
        whole && (1..path.len()).any(|end| self.covers(&path[..end]))
    }

    fn covers(&self, path: &[&str]) -> bool {
        Self::walk(
            &self.parts,
            path,
            |part| part == "**",
            |part, name| {
                let (part, name): (Vec<char>, Vec<char>) =
                    (part.chars().collect(), name.chars().collect());
                Self::walk(
                    &part,
                    &name,
                    |ch| *ch == '*',
                    |ch, own| *ch == '?' || ch == own,
                )
            },
        )
    }

    /// Whether `text` fits `pattern`, where a part that `is_any` stands for
    /// any number of things. Only the last such part is tried again, so it
    /// takes at most one length times the other.
    fn walk<Part, Thing>(
        pattern: &[Part],
        text: &[Thing],
        is_any: impl Fn(&Part) -> bool,
        fits: impl Fn(&Part, &Thing) -> bool,
    ) -> bool {
        let (mut part, mut at) = (0, 0);
        let mut again: Option<(usize, usize)> = None;
        while at < text.len() {
            if pattern.get(part).is_some_and(&is_any) {
                again = Some((part + 1, at));
                part += 1;
            } else if pattern.get(part).is_some_and(|one| fits(one, &text[at])) {
                part += 1;
                at += 1;
            } else if let Some((after, from)) = again {
                again = Some((after, from + 1));
                part = after;
                at = from + 1;
            } else {
                return false;
            }
        }
        pattern[part..].iter().all(is_any)
    }
}
