//! What a README holds that a repair can use.

use alloc::string::String;
use alloc::vec::Vec;

/// The text of a README.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Markdown<'a>(&'a str);

impl<'a> Markdown<'a> {
    pub(crate) fn of(text: &'a str) -> Self {
        Self(text)
    }

    /// The code blocks that look like a Compose file, without their fences.
    pub(crate) fn compose_files(self) -> Vec<String> {
        let mut found = Vec::new();
        let mut open: Option<(&str, usize, String)> = None;
        for line in self.0.lines() {
            let text = line.trim_start();
            match open.take() {
                Some((fence, _, block)) if text.trim_end() == fence => {
                    if block.lines().any(|line| line.trim_end() == "services:") {
                        found.push(block);
                    }
                }
                Some((fence, indent, mut block)) => {
                    // A block in a list is indented as far as its fence.
                    let blank = line.len() - text.len();
                    block.push_str(&line[blank.min(indent)..]);
                    block.push('\n');
                    open = Some((fence, indent, block));
                }
                None => {
                    let fence = ["```", "~~~"].into_iter().find(|one| text.starts_with(one));
                    open = fence.map(|fence| (fence, line.len() - text.len(), String::new()));
                }
            }
        }
        found
    }

    /// The GitHub repository it links to that is called `name` or belongs to
    /// `owner`, as `owner/name`. Links to anything else are badges and tools.
    pub(crate) fn repository(self, owner: &str, name: &str) -> Option<String> {
        let links = self.0.split("github.com/").skip(1).filter_map(|rest| {
            let end = rest
                .find(|letter: char| {
                    !(letter.is_ascii_alphanumeric() || matches!(letter, '/' | '-' | '_' | '.'))
                })
                .unwrap_or(rest.len());
            let mut parts = rest[..end].split('/');
            let (whose, which) = (parts.next()?, parts.next()?);
            let which = which.trim_end_matches('.').trim_end_matches(".git");
            (!whose.is_empty() && !which.is_empty() && !which.starts_with('.'))
                .then_some((whose, which))
        });
        let links: Vec<(&str, &str)> = links.collect();
        let named = links
            .iter()
            .find(|(_, which)| which.eq_ignore_ascii_case(name));
        let same_owner = links
            .iter()
            .find(|(whose, _)| whose.eq_ignore_ascii_case(owner));
        named
            .or(same_owner)
            .map(|(whose, which)| [*whose, "/", *which].concat())
    }
}
