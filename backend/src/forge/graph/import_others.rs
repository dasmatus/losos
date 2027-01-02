//! What GitLab, a Forgejo and Bitbucket say of `octo/garden`.

use super::import_site::Site;
use serde_json::{json, Value};

impl Site {
    fn day(day: u8) -> String {
        format!("2026-01-{day:02}T01:00:00.000+01:00")
    }

    fn says_at(&self, base: &str, answers: &[(&str, Value)]) {
        for (path, answer) in answers {
            self.answers(&format!("{base}{path}"), &answer.to_string());
        }
    }

    /// One issue, one confidential one and one open merge request.
    pub(super) fn fill_gitlab(&self) {
        let octo = json!({ "username": "octocat" });
        let last = "scope=all&state=all&order_by=created_at&sort=desc&per_page=1";
        let all = "scope=all&state=all&order_by=created_at&sort=asc&with_labels_details=true&per_page=100&page=1";
        let issue = |number: i64, hidden: bool| {
            json!({ "iid": number, "title": "Slugs", "description": "Everywhere.", "state": "opened", "author": octo,
                    "labels": [{ "name": "pest", "color": "#ff0000" }], "confidential": hidden, "user_notes_count": 1,
                    "created_at": Self::day(1), "updated_at": Self::day(2), "closed_at": null })
        };
        let head = self.commit("fork");
        let request = json!({
            "iid": 1, "title": "Water less", "description": "", "state": "opened", "author": octo, "labels": [],
            "draft": false, "sha": head, "source_branch": "fork", "target_branch": "main", "source_project_id": 9,
            "target_project_id": 5, "merge_commit_sha": null, "squash_commit_sha": null, "user_notes_count": 2,
            "created_at": Self::day(2), "updated_at": Self::day(3), "merged_at": null, "closed_at": null });
        let note = |id: i64, body: &str, more: Value| {
            let mut note = json!({ "id": id, "body": body, "author": octo, "created_at": Self::day(3), "updated_at": Self::day(3) });
            note.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            note
        };
        let place = json!({ "position": { "head_sha": head, "old_path": "fork", "new_path": "fork", "old_line": null, "new_line": 1 } });
        self.says_at("gitlab.com/api/v4/projects/octo%2Fgarden", &[
            ("", json!({ "path_with_namespace": "octo/garden", "description": "Beds", "default_branch": "main", "visibility": "public" })),
            (&format!("/issues?{last}"), json!([{ "iid": 2 }])),
            (&format!("/merge_requests?{last}"), json!([{ "iid": 1 }])),
            (&format!("/issues?{all}"), json!([issue(1, false), issue(2, true)])),
            (&format!("/merge_requests?{all}"), json!([request])),
            ("/issues/1/notes?sort=asc&order_by=created_at&per_page=100&page=1", json!([
                note(1, "Beer traps.", json!({})), note(2, "changed the label", json!({ "system": true })),
                note(3, "Only for us.", json!({ "internal": true })),
            ])),
            ("/merge_requests/1/discussions?per_page=100&page=1", json!([
                { "notes": [note(4, "Why less?", json!({}))] },
                { "notes": [note(5, "Here.", place), note(6, "Fixed.", json!({}))] },
            ])),
            ("/merge_requests/1/approvals", json!({ "approved_by": [{ "user": octo }] })),
            (&format!("/repository/commits/{head}/statuses?per_page=100&page=1"),
                json!([{ "name": "test", "status": "success", "description": null, "target_url": null }])),
        ]);
    }

    /// The same garden on somebody's own Forgejo.
    pub(super) fn fill_forgejo(&self) {
        let octo = json!({ "login": "octocat" });
        let (head, base) = (self.commit("early"), self.commit("main"));
        let home = json!({ "id": 1 });
        let entry = |number: i64, title: &str| {
            json!({ "number": number, "title": title, "body": "", "user": octo, "labels": [], "state": "open",
                    "created_at": Self::day(1), "updated_at": Self::day(2), "closed_at": null })
        };
        let mut pull = entry(2, "Plant earlier");
        pull.as_object_mut().unwrap().extend(json!({
            "draft": false, "merged_at": null, "merge_commit_sha": null, "merge_base": base,
            "head": { "ref": "early", "sha": head, "repo": home }, "base": { "ref": "main", "sha": base, "repo": home },
        }).as_object().unwrap().clone());
        let said = json!({ "issue_url": "https://git.example.org/octo/garden/issues/1", "pull_request_url": "",
            "body": "Beer traps.", "user": octo, "created_at": Self::day(3), "updated_at": Self::day(3) });
        self.says_at(
            "git.example.org/api/v1",
            &[("/version", json!({ "version": "12.0.0" }))],
        );
        self.says_at("git.example.org/api/v1/repos/octo/garden", &[
            ("", json!({ "full_name": "octo/garden", "description": "Beds", "default_branch": "main", "private": false })),
            ("/issues?state=all&type=issues&sort=oldest&limit=50&page=1", json!([entry(1, "Slugs")])),
            ("/pulls?state=all&type=issues&sort=oldest&limit=50&page=1", json!([pull])),
            ("/issues/comments?sort=created&direction=asc&limit=50&page=1", json!([said])),
            (&format!("/commits/{head}/status?limit=50&page=1"), json!({ "statuses": [
                { "context": "test", "status": "success", "description": "", "target_url": "/octo/garden/actions/runs/1" },
            ] })),
        ]);
    }

    /// One merged pull request with a comment.
    pub(super) fn fill_bitbucket(&self) {
        let octo = json!({ "nickname": "octocat", "display_name": "Octo Cat" });
        let end = |branch: &str| json!({ "branch": { "name": branch }, "commit": { "hash": self.commit(branch)[..12] }, "repository": { "full_name": "octo/garden" } });
        let request = json!({
            "id": 1, "title": "Plant earlier", "description": "", "state": "MERGED", "author": octo, "comment_count": 1,
            "source": end("early"), "destination": end("main"), "merge_commit": { "hash": self.commit("early")[..12] },
            "participants": [], "created_on": "2026-01-01T00:00:00.5+00:00", "updated_on": "2026-01-02T00:00:00+00:00" });
        let comment = json!({ "id": 1, "content": { "raw": "At last." }, "user": octo,
            "created_on": "2026-01-02T00:00:00+00:00", "updated_on": "2026-01-02T00:00:00+00:00" });
        self.says_at("api.bitbucket.org/2.0/repositories/octo/garden", &[
            ("", json!({ "full_name": "octo/garden", "description": "Beds", "mainbranch": { "name": "main" }, "is_private": false })),
            ("/pullrequests?state=OPEN&state=MERGED&state=DECLINED&state=SUPERSEDED&sort=created_on&fields=%2Bvalues.participants&pagelen=50&page=1",
                json!({ "values": [request] })),
            ("/pullrequests/1/comments?sort=created_on&pagelen=100&page=1", json!({ "values": [comment] })),
        ]);
    }
}
