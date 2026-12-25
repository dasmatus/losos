//! The review of the pull request: changes asked for on a line, the fix
//! pushed and approved, and the merge.

use super::review::Review;
use super::*;

impl Review {
    /// Jana asks the owner, who asks for a change on a line of the diff.
    /// The head the change was asked of.
    pub(crate) fn ask_for_changes(&self, number: i64) -> String {
        // She cannot approve her own.
        let (status, doc) = self.api(
            "reviewersRequest",
            self.jana(),
            json!({ "number": number, "input": { "reviewers": ["notshared"] } }),
        );
        assert_eq!(status, 200, "{doc}");
        assert_eq!(doc["reviewers"][0]["state"], "requested");
        let (status, _) = self.api(
            "reviewCreate",
            self.jana(),
            json!({ "number": number, "input": { "event": "APPROVE" } }),
        );
        assert_eq!(status, 422);
        // Line 4 is in the diff, line 40 is not.
        let (status, _) = self.api(
            "reviewCreate",
            self.owner(),
            json!({
                "number": number,
                "input": {
                    "event": "REQUEST_CHANGES",
                    "comments": [{ "path": "README.md", "line": 40, "body": "?" }],
                },
            }),
        );
        assert_eq!(status, 422);
        let (status, review) = self.api(
            "reviewCreate",
            self.owner(),
            json!({
                "number": number,
                "input": {
                    "event": "REQUEST_CHANGES",
                    "body": "Almost.",
                    "comments": [{ "path": "README.md", "line": 4, "body": "Keep two weeks." }],
                },
            }),
        );
        assert_eq!(status, 200, "{review}");
        let (_, doc) = self.api("pull", self.owner(), json!({ "number": number }));
        assert_eq!(doc["reviewers"][0]["login"], "notshared");
        assert_eq!(doc["reviewers"][0]["state"], "changes_requested");
        // A person who answered is still marked as one, as a requested one is.
        assert_eq!(doc["reviewers"][0]["is_bot"], false);
        self.answer_the_comment(number);
        doc["head"]["sha"].as_str().unwrap().to_string()
    }

    /// Jana answers the line comment and resolves it.
    fn answer_the_comment(&self, number: i64) {
        let (_, lines) = self.api("lineComments", self.jana(), json!({ "number": number }));
        let first = lines[0]["id"].as_i64().unwrap();
        assert_eq!(lines[0]["line"], 4);
        assert_eq!(lines[0]["side"], "new");
        let (status, reply) = self.api(
            "lineCommentReply",
            self.jana(),
            json!({ "number": number, "input": { "in_reply_to": first, "body": "Done." } }),
        );
        assert_eq!(status, 200, "{reply}");
        assert_eq!(reply["in_reply_to"], first);
        let (status, resolved) = self.api(
            "lineCommentResolve",
            self.jana(),
            json!({ "id": first, "input": { "resolved": true } }),
        );
        assert_eq!(status, 200, "{resolved}");
        assert_eq!(resolved["resolved"], true);
        assert_eq!(resolved["resolved_by"]["login"], "jana");
    }

    /// She pushes the fix; a review of the old head is refused, of the new
    /// one taken. The new head.
    pub(crate) fn fix_and_approve(&self, number: i64, wt: &Path, old_head: &str) -> String {
        std::fs::write(
            wt.join("README.md"),
            "# app\n\nBack up every night.\nKeep two weeks.\n",
        )
        .unwrap();
        ok(&git(wt, &["commit", "-qam", "Keep two weeks"]));
        ok(&git(wt, &["push", "-q"]));
        let (status, _) = self.api(
            "reviewCreate",
            self.owner(),
            json!({ "number": number, "input": { "event": "APPROVE", "commit_id": old_head } }),
        );
        assert_eq!(status, 409);
        let (_, doc) = self.api("pull", self.owner(), json!({ "number": number }));
        let new_head = doc["head"]["sha"].as_str().unwrap().to_string();
        assert_ne!(new_head, old_head);
        let (status, _) = self.api(
            "reviewCreate",
            self.owner(),
            json!({
                "number": number,
                "input": { "event": "APPROVE", "body": "Thanks.", "commit_id": new_head },
            }),
        );
        assert_eq!(status, 200);
        let (_, doc) = self.api("pull", self.owner(), json!({ "number": number }));
        assert_eq!(doc["reviewers"][0]["state"], "approved");
        let (_, list) = self.api("worktrees", self.owner(), json!({}));
        assert_eq!(list[0]["head"], new_head.as_str());
        new_head
    }

    /// A conversation comment, then the merge: a merge commit on main with
    /// both parents, the branch gone. The bare repository.
    pub(crate) fn merge(&self, number: i64, new_head: &str) -> PathBuf {
        let (status, _) = self.api(
            "repoCommentCreate",
            self.owner(),
            json!({ "number": number, "input": { "body": "Merging." } }),
        );
        assert_eq!(status, 200);
        let (status, merged) = self.api(
            "pullMerge",
            self.owner(),
            json!({
                "number": number,
                "input": { "style": "merge", "head_commit_id": new_head, "delete_branch": true },
            }),
        );
        assert_eq!(status, 200, "{merged}");
        assert_eq!(merged["merged"], true);
        assert_eq!(merged["state"], "closed");
        assert_eq!(merged["merged_by"]["login"], "notshared");
        // The merge closes the issue made for it.
        self.made("done");
        let bare = self.s().state.join("repositories/notshared/app.git");
        let parents = ok(&git(&bare, &["log", "-1", "--format=%P", "main"]));
        assert_eq!(parents.split_whitespace().count(), 2);
        assert!(parents.contains(new_head));
        let gone = ["rev-parse", "--verify", "-q", "refs/heads/fix-backup"];
        assert!(!git(&bare, &gone).status.success());
        // The merged pull request still shows its diff.
        let (_, files) = self.api("pullFiles", self.owner(), json!({ "number": number }));
        assert_eq!(files[0]["filename"], "README.md");
        let (status, _) = self.api(
            "pullMerge",
            self.owner(),
            json!({ "number": number, "input": {} }),
        );
        assert_eq!(status, 409);
        bare
    }
}
