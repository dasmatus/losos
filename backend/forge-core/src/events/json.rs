//! The JSON the socket consumers get.

use super::Event;
use serde_json::{json, Value};

impl Event {
    /// The contract is in backend/src/ci/events.rs.
    #[must_use]
    pub fn to_json(&self) -> Value {
        match self {
            Event::Push {
                owner,
                repo,
                private,
                r#ref,
                before,
                after,
                pusher,
                chat_room,
            } => json!({
                "kind": "push",
                "owner": owner,
                "repo": repo,
                "private": private,
                "ref": r#ref,
                "before": before,
                "after": after,
                "pusher": pusher,
                "chatRoom": chat_room,
            }),
            Event::PullRequest {
                action,
                owner,
                repo,
                private,
                pr,
                chat_room,
            } => json!({
                "kind": "pull_request",
                "action": action,
                "owner": owner,
                "repo": repo,
                "private": private,
                "number": pr.number(),
                "title": pr.title(),
                "headRef": pr.head_ref(),
                "headSha": pr.head_sha(),
                "baseRef": pr.base_ref(),
                "author": pr.author(),
                "actor": pr.actor(),
                "chatRoom": chat_room,
            }),
            Event::Issue {
                action,
                owner,
                repo,
                private,
                number,
                key,
                title,
                author,
                chat_room,
            } => json!({
                "kind": "issue",
                "action": action,
                "owner": owner,
                "repo": repo,
                "private": private,
                "number": number,
                "key": key,
                "title": title,
                "author": author,
                "chatRoom": chat_room,
            }),
            Event::Status {
                owner,
                repo,
                private,
                sha,
                context,
                state,
                description,
                chat_room,
            } => json!({
                "kind": "status",
                "owner": owner,
                "repo": repo,
                "private": private,
                "sha": sha,
                "context": context,
                "state": state,
                "description": description,
                "chatRoom": chat_room,
            }),
        }
    }
}
