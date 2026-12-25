//! The tools LosOS already has. An external MCP server with one of these
//! names duplicates one of them, so the store leaves it out.

/// The names of the box's own MCP tools.
pub struct BuiltIn;

impl BuiltIn {
    /// The tools `losos-mcp` names itself, in
    /// `backend/src/bin/losos-mcp/tools.rs`, whose tests hold the two equal.
    #[must_use]
    pub fn losos_mcp() -> &'static [&'static str] {
        &[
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
        ]
    }

    /// The companion's tools, in `admin-ui/tui/src/agents/mcp.rs`.
    #[must_use]
    pub fn companion() -> &'static [&'static str] {
        &[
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
        ]
    }
}
