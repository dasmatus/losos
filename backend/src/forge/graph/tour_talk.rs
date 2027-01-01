//! The part of the tour that is writing on a pull request.

use serde_json::{json, Value};

use super::tour::Tour;

impl Tour {
    /// Comments changed and deleted, labels, people, and merging by itself,
    /// which waits: bob asks for changes.
    pub(super) async fn talk(&mut self, number: &Value, line: &Value, sha: &str) {
        let one = json!({ "number": number });
        let with = |input: Value| json!({ "number": number, "input": input });
        let words = |id: &Value, body: &str| json!({ "id": id, "input": { "body": body } });

        let comment = self.notes("repoCommentCreate", with(json!({ "body": "Yo" })));
        let id = comment.await["id"].clone();
        let edited = self.notes("repoCommentEdit", words(&id, "Hello")).await;
        assert_eq!(edited["body"], "Hello");
        assert!(edited["edited_at"].is_string());
        let gone = json!({ "id": id });
        assert_eq!(self.notes("repoCommentDelete", gone).await, true);

        let reply = json!({ "in_reply_to": line, "body": "Because" });
        let reply = self.notes("lineCommentReply", with(reply)).await;
        let edited = words(&reply["id"], "For the plan");
        let edited = self.notes("lineCommentEdit", edited).await;
        assert!(edited["edited_at"].is_string());
        let gone = json!({ "id": reply["id"] });
        assert_eq!(self.notes("lineCommentDelete", gone).await, true);

        let labels = with(json!({ "labels": ["docs", "Plan"] }));
        let pull = self.notes("pullLabels", labels).await;
        assert_eq!(pull["labels"].as_array().unwrap().len(), 2);
        let people = with(json!({ "assignees": ["bob"] }));
        let pull = self.notes("pullAssignees", people).await;
        assert_eq!(pull["assignees"][0]["login"], "bob");

        let auto = with(json!({ "style": "squash", "head_commit_id": sha }));
        let pull = self.notes("pullAutoMerge", auto).await;
        assert_eq!(pull["auto_merge"]["waits_for"], "changes", "{pull}");
        let pull = self.notes("pullAutoMergeStop", one).await;
        assert_eq!(pull["auto_merge"], Value::Null);
    }
}
