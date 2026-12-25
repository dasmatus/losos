//! The names LosOS already implements. A catalogue entry with one of them
//! duplicates something this box has, so it is not offered.

use alloc::{
    collections::BTreeSet,
    string::{String, ToString},
};

/// The two MCP servers LosOS brings itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ToolServer {
    /// `backend/src/bin/losos-mcp/tools.rs`, on the box, whose tests hold
    /// the two equal.
    Box,
    /// `admin-ui/tui/src/agents/mcp.rs`, on a person's computer.
    Companion,
}

impl ToolServer {
    /// The names of its tools.
    #[must_use]
    pub fn tools(self) -> &'static [&'static str] {
        match self {
            Self::Box => &[
                "box_status",
                "me",
                "cloud_search",
                "cloud_files",
                "repos_list",
                "repos_search",
                "mail_mailboxes",
                "mail_search",
                "tag_view",
                "statistics",
                "apps_list",
                "problems_list",
                "tag_ask",
                "tag_assistant",
                "tag_skill",
                "tag_clearance",
                "mcp_install",
                "mcp_list",
                "mcp_remove",
                "store_installed_services",
                "skill_list",
            ],
            Self::Companion => &[
                "whoami",
                "box_status",
                "cloud_list_folder",
                "cloud_find_files",
                "cloud_search_text",
                "git_list_repositories",
                "git_search_code",
                "mail_list_folders",
                "mail_search",
                "mail_read",
            ],
        }
    }
}

/// The names that are taken, each in the form [`Self::plain`] gives.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Taken(BTreeSet<String>);

impl Taken {
    /// The tools of the two servers.
    #[must_use]
    pub fn tools() -> Self {
        Self(
            [ToolServer::Box, ToolServer::Companion]
                .into_iter()
                .flat_map(ToolServer::tools)
                .map(|name| Self::plain(name))
                .collect(),
        )
    }

    /// The same, and the box's own skills by their slugs.
    #[must_use]
    pub fn with_skills<'a>(slugs: impl IntoIterator<Item = &'a str>) -> Self {
        let mut taken = Self::tools();
        taken.0.extend(slugs.into_iter().map(Self::plain));
        taken
    }

    /// Whether `name` is one of them.
    #[must_use]
    pub fn holds(&self, name: &str) -> bool {
        self.0.contains(&Self::plain(name))
    }

    /// Case and punctuation-insensitive, so a catalog entry called `Box Status`
    /// or `git.repos` is recognised as already implemented too.
    #[must_use]
    pub fn plain(name: &str) -> String {
        let mut out = String::new();
        for letter in name.chars() {
            if letter.is_ascii_alphanumeric() {
                out.push(letter.to_ascii_lowercase());
            } else if !out.ends_with('_') {
                out.push('_');
            }
        }
        out.trim_matches('_').to_string()
    }
}
