//! The review of the pull request: changes asked for on a line, the fix
//! pushed and approved, and the merge.

use super::review::Review;
use super::*;

impl Review {
    /// Jana asks the owner, who asks for a change on a line of the diff.
    /// The head the change was asked of.
    pub(crate) fn ask_for_changes(&self, number: i64) -> String {
        let pulls = format!("/pulls/{number}");
        // She cannot approve her own.
        let (status, doc) = self.api(
            "POST",
            &format!("{pulls}/requested_reviewers"),
            &self.jana,
            Some(r#"{"reviewers":["notshared"]}"#),
        );
        assert_eq!(status, 200, "{doc}");
        assert_eq!(doc["reviewers"][0]["state"], "requested");
        let approve = Some(r#"{"event":"APPROVE"}"#);
        let (status, _) = self.api("POST", &format!("{pulls}/reviews"), &self.jana, approve);
        assert_eq!(status, 422);
        // Line 4 is in the diff, line 40 is not.
        let (status, _) = self.api(
            "POST",
            &format!("{pulls}/reviews"),
            &self.owner,
            Some(
                r#"{"event":"REQUEST_CHANGES","comments":[{"path":"README.md","line":40,"body":"?"}]}"#,
            ),
        );
        assert_eq!(status, 422);
        let (status, review) = self.api(
            "POST",
            &format!("{pulls}/reviews"),
            &self.owner,
            Some(
                r#"{"event":"REQUEST_CHANGES","body":"Almost.","comments":[{"path":"README.md","line":4,"body":"Keep two weeks."}]}"#,
            ),
        );
        assert_eq!(status, 201, "{review}");
        let (_, doc) = self.api("GET", &pulls, &self.owner, None);
        assert_eq!(doc["reviewers"][0]["login"], "notshared");
        assert_eq!(doc["reviewers"][0]["state"], "changes_requested");
        // A person who answered is still marked as one, as a requested one is.
        assert_eq!(doc["reviewers"][0]["is_bot"], false);
        self.answer_the_comment(&pulls);
        doc["head"]["sha"].as_str().unwrap().to_string()
    }

    /// Jana answers the line comment and resolves it.
    fn answer_the_comment(&self, pulls: &str) {
        let (_, lines) = self.api("GET", &format!("{pulls}/comments"), &self.jana, None);
        let first = lines[0]["id"].as_i64().unwrap();
        assert_eq!(lines[0]["line"], 4);
        assert_eq!(lines[0]["side"], "new");
        let (status, reply) = self.api(
            "POST",
            &format!("{pulls}/comments"),
            &self.jana,
            Some(&format!(r#"{{"in_reply_to":{first},"body":"Done."}}"#)),
        );
        assert_eq!(status, 201, "{reply}");
        assert_eq!(reply["in_reply_to"], first);
        let (status, resolved) = self.api(
            "PATCH",
            &format!("/pulls/comments/{first}"),
            &self.jana,
            Some(r#"{"resolved":true}"#),
        );
        assert_eq!(status, 200, "{resolved}");
        assert_eq!(resolved["resolved"], true);
        assert_eq!(resolved["resolved_by"]["login"], "jana");
    }

    /// She pushes the fix; a review of the old head is refused, of the new
    /// one taken. The new head.
    pub(crate) fn fix_and_approve(&self, number: i64, wt: &Path, old_head: &str) -> String {
        let pulls = format!("/pulls/{number}");
        std::fs::write(
            wt.join("README.md"),
            "# app\n\nBack up every night.\nKeep two weeks.\n",
        )
        .unwrap();
        ok(&git(wt, &["commit", "-qam", "Keep two weeks"]));
        ok(&git(wt, &["push", "-q"]));
        let (status, _) = self.api(
            "POST",
            &format!("{pulls}/reviews"),
            &self.owner,
            Some(&format!(
                r#"{{"event":"APPROVE","commit_id":"{old_head}"}}"#
            )),
        );
        assert_eq!(status, 409);
        let (_, doc) = self.api("GET", &pulls, &self.owner, None);
        let new_head = doc["head"]["sha"].as_str().unwrap().to_string();
        assert_ne!(new_head, old_head);
        let (status, _) = self.api(
            "POST",
            &format!("{pulls}/reviews"),
            &self.owner,
            Some(&format!(
                r#"{{"event":"APPROVE","body":"Thanks.","commit_id":"{new_head}"}}"#
            )),
        );
        assert_eq!(status, 201);
        let (_, doc) = self.api("GET", &pulls, &self.owner, None);
        assert_eq!(doc["reviewers"][0]["state"], "approved");
        let (_, list) = self.api("GET", "/worktrees", &self.owner, None);
        assert_eq!(list[0]["head"], new_head.as_str());
        new_head
    }

    /// A conversation comment, then the merge: a merge commit on main with
    /// both parents, the branch gone. The bare repository.
    pub(crate) fn merge(&self, number: i64, new_head: &str) -> PathBuf {
        let comment = Some(r#"{"body":"Merging."}"#);
        let comments = format!("/issues/{number}/comments");
        let (status, _) = self.api("POST", &comments, &self.owner, comment);
        assert_eq!(status, 201);
        let (status, merged) = self.api(
            "POST",
            &format!("/pulls/{number}/merge"),
            &self.owner,
            Some(&format!(
                r#"{{"style":"merge","head_commit_id":"{new_head}","delete_branch":true}}"#
            )),
        );
        assert_eq!(status, 200, "{merged}");
        assert_eq!(merged["merged"], true);
        assert_eq!(merged["state"], "closed");
        assert_eq!(merged["merged_by"]["login"], "notshared");
        // The merge closes the issue made for it.
        self.made("done");
        let bare = self.s.state.join("repositories/notshared/app.git");
        let parents = ok(&git(&bare, &["log", "-1", "--format=%P", "main"]));
        assert_eq!(parents.split_whitespace().count(), 2);
        assert!(parents.contains(new_head));
        let gone = ["rev-parse", "--verify", "-q", "refs/heads/fix-backup"];
        assert!(!git(&bare, &gone).status.success());
        // The merged pull request still shows its diff.
        let (_, files) = self.api("GET", &format!("/pulls/{number}/files"), &self.owner, None);
        assert_eq!(files[0]["filename"], "README.md");
        let again = format!("/pulls/{number}/merge");
        let (status, _) = self.api("POST", &again, &self.owner, Some("{}"));
        assert_eq!(status, 409);
        bare
    }
}
