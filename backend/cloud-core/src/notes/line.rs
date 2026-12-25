//! One line of a note's text: whether it is shown at all, and the tags and
//! links in it.

use super::scan::{Decode, Link};
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// What carries over from line to line: an open code fence and an open
/// %%comment%%.
#[derive(Debug, Default)]
pub(super) struct Spoken {
    fence: Option<String>,
    comment: bool,
}

impl Spoken {
    /// The next line without its code and comments, or `None` for a line
    /// that is code.
    pub(super) fn take(&mut self, line: &str) -> Option<String> {
        let bare = line.trim_start();
        let lead = line.len() - bare.len();
        let marker: String = bare.chars().take_while(|&c| c == '`' || c == '~').collect();
        if let Some(fence) = &self.fence {
            if marker.len() >= fence.len()
                && marker.starts_with(&fence[..1])
                && bare.trim_end() == marker
                && !self.comment
            {
                self.fence = None;
            }
            return None;
        }
        if lead <= 3 && marker.len() >= 3 && !self.comment {
            let tick = marker.chars().next().unwrap_or('`');
            self.fence = Some(marker.chars().take_while(|&c| c == tick).collect());
            return None;
        }
        // Four spaces in and outside a list: indented code.
        if lead >= 4 && !bare.starts_with(['-', '*', '+']) && !self.comment {
            let numbered = bare
                .split_once(". ")
                .is_some_and(|(number, _)| number.chars().all(|c| c.is_ascii_digit()));
            if !numbered {
                return None;
            }
        }
        Some(self.visible(line))
    }

    /// Take %%comments%% and `inline code` out of a line, keeping the rest.
    fn visible(&mut self, line: &str) -> String {
        let mut out = String::new();
        let mut rest = line;
        loop {
            if self.comment {
                match rest.find("%%") {
                    Some(at) => {
                        self.comment = false;
                        rest = &rest[at + 2..];
                    }
                    None => return out,
                }
            }
            match (rest.find("%%"), rest.find('`')) {
                (Some(comment), code) if code.is_none_or(|code| comment < code) => {
                    out.push_str(&rest[..comment]);
                    self.comment = true;
                    rest = &rest[comment + 2..];
                }
                (_, Some(code)) => {
                    out.push_str(&rest[..code]);
                    let ticks = rest[code..].chars().take_while(|&c| c == '`').count();
                    let fence = &rest[code..code + ticks];
                    if let Some(end) = rest[code + ticks..].find(fence) {
                        rest = &rest[code + ticks + end + ticks..];
                    } else {
                        out.push_str(&rest[code..]);
                        return out;
                    }
                }
                _ => {
                    out.push_str(rest);
                    return out;
                }
            }
        }
    }
}

/// A line's visible text.
#[derive(Debug, Clone, Copy)]
pub(super) struct Line<'a>(pub(super) &'a str);

impl<'a> Line<'a> {
    /// The line after a heading's own `#`s, which are not tags.
    pub(super) fn without_heading(&self) -> &'a str {
        let body = self.0.trim_start();
        let hashes = body.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) && body[hashes..].starts_with([' ', '\t']) {
            &body[hashes..]
        } else {
            body
        }
    }

    /// `#tag` after a space or at the start: letters, digits, `_`, `-`, `/`,
    /// and not digits alone (`#1` is no tag).
    pub(super) fn tags(&self, out: &mut Vec<String>) {
        let mut before = ' ';
        let mut chars = self.0.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            if c == '#' && (before.is_whitespace() || matches!(before, '(' | '[' | '{' | ',' | ';'))
            {
                let tag: String = self.0[i + 1..]
                    .chars()
                    .take_while(|&c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/'))
                    .collect();
                let tag = tag.trim_end_matches('/');
                if !tag.is_empty() && tag.chars().any(|c| !c.is_ascii_digit()) {
                    out.push(tag.to_owned());
                    for _ in 0..tag.chars().count() {
                        chars.next();
                    }
                    before = 'x';
                    continue;
                }
            }
            before = c;
        }
    }

    /// `[[…]]` and `![[…]]`.
    pub(super) fn wikilinks(&self, out: &mut Vec<Link>) {
        let mut rest = self.0;
        while let Some(at) = rest.find("[[") {
            let embed = at > 0 && rest.as_bytes()[at - 1] == b'!';
            let after = &rest[at + 2..];
            let Some(end) = after.find("]]") else { break };
            let inner = &after[..end];
            let target = inner.replace("\\|", "|");
            let target = target.split('|').next().unwrap_or_default();
            let target = target.split('#').next().unwrap_or_default().trim();
            if !target.is_empty() && !inner.contains("[[") {
                out.push(Link {
                    target: target.to_owned(),
                    embed,
                });
            }
            rest = &after[end + 2..];
        }
    }

    /// `[text](path.note)` and `![alt](picture.png)` to files in the vault,
    /// not to other sites.
    pub(super) fn markdown_links(&self, decode: Decode, out: &mut Vec<Link>) {
        let mut rest = self.0;
        while let Some(at) = rest.find("](") {
            let embed = rest[..at]
                .rfind('[')
                .is_some_and(|open| open > 0 && rest.as_bytes()[open - 1] == b'!');
            let after = &rest[at + 2..];
            let Some(end) = after.find(')') else { break };
            let href = after[..end].trim();
            let href = href
                .strip_prefix('<')
                .and_then(|inner| inner.strip_suffix('>'))
                .unwrap_or_else(|| href.split_whitespace().next().unwrap_or_default());
            let path = href.split('#').next().unwrap_or_default();
            let outside = path.contains(':') || path.starts_with("//");
            if !path.is_empty() && !outside {
                out.push(Link {
                    target: decode(path).unwrap_or_else(|| path.to_owned()),
                    embed,
                });
            }
            rest = &after[end + 1..];
        }
    }
}
