//! What each request to LosOS Repos carries.

use super::super::{AppRepo, RepoDefault};
use super::GitOp;
use alloc::string::{String, ToString};
use serde_json::json;

impl GitOp {
    /// The JSON body, or `None` for a read.
    #[must_use]
    pub fn body(&self) -> Option<String> {
        let doc = match self {
            GitOp::ListRepos { .. } | GitOp::SearchRepos { .. } | GitOp::RepoAs { .. } => {
                return None
            }
            GitOp::SetChatRoom { room, .. } => json!({ "chat_room": room }),
            GitOp::EnsureUser {
                full_name,
                email,
                admin,
                ..
            } => {
                let mut doc = json!({ "full_name": full_name, "email": email });
                if let Some(admin) = admin {
                    doc["admin"] = json!(admin);
                }
                doc
            }
            GitOp::EnsureRepo { branch, .. } => json!({
                "private": true,
                "default_branch": branch,
                "description": RepoDefault::Description.as_str(),
            }),
            GitOp::EnsureAppRepo { .. } => json!({
                "private": true,
                "default_branch": AppRepo::Branch.as_str(),
                "description": AppRepo::Description.as_str(),
            }),
            GitOp::CreateToken { name, scopes, .. } => json!({
                "name": name,
                "scopes": scopes,
                "replace": true,
            }),
        };
        Some(doc.to_string())
    }
}
