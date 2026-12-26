//! What a link calls a page, a file or a heading.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use super::Page;

/// How often each name is taken, for the names of notes and files.
#[derive(Debug)]
pub(super) struct Names {
    pages: BTreeMap<String, usize>,
    files: BTreeMap<String, usize>,
}

impl Names {
    pub(super) fn new(pages: &[Page], files: &[String]) -> Names {
        let mut names = Names {
            pages: BTreeMap::new(),
            files: BTreeMap::new(),
        };
        for page in pages {
            let name = Names::bare(Names::file(page.path())).to_lowercase();
            *names.pages.entry(name).or_default() += 1;
        }
        for file in files {
            let name = Names::file(file).to_lowercase();
            *names.files.entry(name).or_default() += 1;
        }
        names
    }

    /// The last part of a path.
    pub(super) fn file(path: &str) -> &str {
        path.rsplit('/').next().unwrap_or(path)
    }

    /// A path without a note's ending.
    fn bare(path: &str) -> &str {
        let ending = |(stem, ending): (&'_ str, &str)| {
            let note = ending.eq_ignore_ascii_case("note") || ending.eq_ignore_ascii_case("md");
            note.then_some(stem.len())
        };
        let long = path.rsplit_once('.').and_then(ending);
        &path[..long.unwrap_or(path.len())]
    }

    /// Whether a link can hold a name: these letters end or split one.
    pub(super) fn can_link(name: &str) -> bool {
        !name.contains(['[', ']', '|', '#', '\n'])
    }

    /// A note's name when no other has it, else its path, as Obsidian writes
    /// them.
    pub(super) fn page(&self, path: &str) -> String {
        let path = Names::bare(path);
        let name = Names::file(path);
        let shared = self.pages.get(&name.to_lowercase()) > Some(&1);
        if shared { path } else { name }.to_string()
    }

    pub(super) fn attachment(&self, path: &str) -> String {
        let name = Names::file(path);
        let shared = self.files.get(&name.to_lowercase()) > Some(&1);
        if shared { path } else { name }.to_string()
    }

    /// The page a link's target names: by its path, its name or an alias.
    pub(super) fn find<'a>(pages: &'a [Page], target: &str) -> Option<&'a Page> {
        let target = Names::bare(target.trim_start_matches('/')).to_lowercase();
        let path = |page: &&Page| Names::bare(page.path()).to_lowercase() == target;
        let name = |page: &&Page| {
            Names::bare(page.path())
                .to_lowercase()
                .strip_suffix(&target)
                .is_some_and(|folder| folder.ends_with('/'))
        };
        let alias = |page: &&Page| {
            let mut aliases = page.aliases().iter();
            aliases.any(|alias| alias.to_lowercase() == target)
        };
        let find = |wanted: &dyn Fn(&&Page) -> bool| pages.iter().find(|page| wanted(page));
        find(&path).or_else(|| find(&name)).or_else(|| find(&alias))
    }

    /// A heading as a link writes it, without its `#`s.
    pub(super) fn heading(written: &str) -> String {
        let text = written.trim_matches(['#', ' ', '\t']);
        let text = text.replace(['[', ']', '|', '#', '^'], " ");
        text.split_whitespace().collect::<Vec<&str>>().join(" ")
    }

    /// `Guides/Getting-started` as `Guides/Getting started`.
    pub(super) fn title(name: &str) -> String {
        let parts = name.split('/').map(Names::spoken);
        parts.collect::<Vec<String>>().join("/")
    }

    /// A dash is a space in a wiki's names, where a space gives it back.
    fn spoken(part: &str) -> String {
        let exact = part.contains("--") || part.starts_with('-') || part.ends_with('-');
        if exact {
            return part.to_string();
        }
        part.replace('-', " ")
    }

    /// The link to a wiki page from a page in `folder`. One that needs a
    /// path shows the title instead.
    pub(super) fn wiki(name: &str, folder: &str) -> String {
        let parts: Vec<&str> = name.split('/').collect();
        let from: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
        let last = parts.len() - 1;
        let pairs = parts[..last].iter().zip(&from);
        let shared = pairs
            .take_while(|(one, other)| one.eq_ignore_ascii_case(other))
            .count();
        let mut path = vec![String::from(".."); from.len() - shared];
        path.extend(parts[shared..].iter().map(|part| Names::spoken(part)));
        if path.len() == 1 {
            return path.remove(0);
        }
        [path.join("/"), Names::spoken(parts[last])].join("|")
    }
}
