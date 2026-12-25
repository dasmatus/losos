//! The `github` context.

use super::{Event, Workflow};
use alloc::format;
use alloc::string::ToString;
use serde_json::{json, Value};

/// What every job of a run knows about it: `github`, the base the
/// runner's contexts start from.
#[derive(losos_fields::Fields)]
#[fields(with(event), build)]
pub struct RunInfo<'a> {
    owner: &'a str,
    repo: &'a str,
    run_id: i64,
    run_number: i64,
    workflow: &'a Workflow,
    event: &'a Event,
    /// `https://<box>/git`, `github.server_url`.
    server_url: &'a str,
}

impl RunInfo<'_> {
    /// `github.event`: what GitHub's webhook would have said.
    fn payload(&self, full: &str) -> Value {
        let repository = json!({
            "name": self.repo,
            "full_name": full,
            "owner": { "login": self.owner, "name": self.owner },
            "html_url": format!("{}/{full}", self.server_url),
            "clone_url": format!("{}/{full}.git", self.server_url),
        });
        match self.event {
            Event::Push {
                r#ref,
                before,
                after,
                pusher,
            } => json!({
                "ref": r#ref, "before": before, "after": after,
                "pusher": { "name": pusher },
                "head_commit": { "id": after },
                "repository": repository,
                "sender": { "login": pusher },
            }),
            Event::Dispatch { r#ref, actor, .. } => {
                json!({ "ref": r#ref, "inputs": {}, "repository": repository, "sender": { "login": actor } })
            }
        }
    }

    /// The `github` context of a run (the job's id is filled in per job).
    #[must_use]
    pub fn github_context(&self) -> Value {
        let full = format!("{}/{}", self.owner, self.repo);
        let payload = self.payload(&full);
        let git_ref = self.event.git_ref();
        let ref_type = if git_ref.starts_with("refs/tags/") {
            "tag"
        } else {
            "branch"
        };
        let ref_name = Event::short_ref(&git_ref).to_string();
        json!({
            "event_name": self.event.name(),
            "event": payload,
            "sha": self.event.sha(),
            "ref": git_ref,
            "ref_name": ref_name,
            "ref_type": ref_type,
            "ref_protected": false,
            "head_ref": "",
            "base_ref": "",
            "repository": full,
            "repository_owner": self.owner,
            "repositoryUrl": format!("{}/{full}.git", self.server_url),
            "actor": self.event.actor(),
            "triggering_actor": self.event.actor(),
            "run_id": self.run_id.to_string(),
            "run_number": self.run_number.to_string(),
            "run_attempt": "1",
            "workflow": self.workflow.name,
            "workflow_ref": format!("{full}/{}@{git_ref}", self.workflow.file),
            "server_url": self.server_url,
            "api_url": format!("{}/api/v1", self.server_url),
            "graphql_url": format!("{}/api/graphql", self.server_url),
            "workspace": "/github/workspace",
            "action": "",
            "token": "",
            "retention_days": "0",
            "secret_source": "None",
        })
    }
}
