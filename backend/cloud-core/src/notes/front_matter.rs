//! The few properties the box reads from a note's front matter. A full YAML
//! reader is the web app's (it shows every property); these are the keys
//! Obsidian itself gives a meaning, in the shapes it writes them.

use super::scan::Scanned;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// The lines between a note's opening `---` and the closing one.
#[derive(Debug, Clone, Copy)]
pub(super) struct FrontMatter<'a>(&'a str);

impl<'a> FrontMatter<'a> {
    /// The front matter and where the text starts, in bytes.
    pub(super) fn split(text: &'a str) -> (Option<Self>, usize) {
        let Some(rest) = text
            .strip_prefix("---\n")
            .or_else(|| text.strip_prefix("---\r\n"))
        else {
            return (None, 0);
        };
        let start = text.len() - rest.len();
        let mut at = 0;
        for line in rest.split_inclusive('\n') {
            let bare = line.trim_end();
            if bare == "---" || bare == "..." {
                return (Some(FrontMatter(&rest[..at])), start + at + line.len());
            }
            at += line.len();
        }
        (None, 0)
    }

    /// A scalar as YAML writes it: quotes off.
    fn unquote(value: &str) -> String {
        let value = value.trim();
        if value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            return value[1..value.len() - 1].to_owned();
        }
        value.to_owned()
    }

    /// `[a, "b"]`, `a, b` or `a b` (tags only), as a list.
    fn inline_list(value: &str, spaces: bool) -> Vec<String> {
        let value = value.trim();
        let value = value
            .strip_prefix('[')
            .and_then(|value| value.strip_suffix(']'))
            .unwrap_or(value);
        value
            .split(|c: char| c == ',' || (spaces && c.is_whitespace()))
            .map(Self::unquote)
            .filter(|item| !item.is_empty())
            .collect()
    }

    /// Put what the properties say into `out`.
    pub(super) fn read(&self, out: &mut Scanned) {
        let mut key: Option<String> = None;
        for line in self.0.lines() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            let indented = line.starts_with(' ') || line.starts_with('\t');
            if let (true, Some(key), Some(item)) = (
                indented || line.starts_with('-'),
                key.as_deref(),
                line.trim_start().strip_prefix('-'),
            ) {
                Self::list_item(key, item, out);
                continue;
            }
            if indented {
                continue;
            }
            let Some((name, value)) = line.split_once(':') else {
                key = None;
                continue;
            };
            let name = name.trim().to_ascii_lowercase();
            Self::property(&name, value.trim(), out);
            key = Some(name);
        }
    }

    fn list_item(key: &str, item: &str, out: &mut Scanned) {
        let item = Self::unquote(item);
        if item.is_empty() {
            return;
        }
        match key {
            "tags" | "tag" => out.tags_mut().push(item.trim_start_matches('#').to_owned()),
            "aliases" | "alias" => out.aliases_mut().push(item),
            _ => {}
        }
    }

    fn property(name: &str, value: &str, out: &mut Scanned) {
        match name {
            "title" if !value.is_empty() => out.set_title(Some(Self::unquote(value))),
            "tags" | "tag" => out.tags_mut().extend(
                Self::inline_list(value, true)
                    .into_iter()
                    .map(|tag| tag.trim_start_matches('#').to_owned()),
            ),
            "aliases" | "alias" => out.aliases_mut().extend(Self::inline_list(value, false)),
            "publish" => *out.private_mut() |= Self::unquote(value).eq_ignore_ascii_case("false"),
            "private" => *out.private_mut() |= Self::unquote(value).eq_ignore_ascii_case("true"),
            _ => {}
        }
    }
}
