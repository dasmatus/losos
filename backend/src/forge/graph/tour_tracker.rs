//! The part of the tour that is the issue tracker's.

use serde_json::{json, Value};

use super::tour::Tour;

impl Tour {
    pub(super) async fn project(&mut self) -> Value {
        let input =
            json!({ "name": "Notes", "key": "NOT", "visibility": "internal", "repo": "eva/notes" });
        self.eva("projectCreate", json!({ "input": input })).await;
        let edit = json!({ "key": "NOT", "input": { "lead": "eva" } });
        self.eva("projectEdit", edit).await;
        let bob = json!({ "key": "NOT", "login": "bob", "input": { "role": "write" } });
        self.eva("memberSet", bob).await;
        let project = self.eva("project", json!({ "key": "NOT" })).await;
        assert_ne!(project["members"], Value::Null);
        self.notes("repoProject", json!({})).await;
        let of = |input: Value| json!({ "key": "NOT", "input": input });
        for (kind, input) in [
            ("state", json!({ "name": "Later", "category": "backlog" })),
            ("label", json!({ "name": "late" })),
            (
                "cycle",
                json!({ "name": "One", "starts": "2030-01-01", "ends": "2030-01-08" }),
            ),
        ] {
            let made = self.eva(&format!("{kind}Create"), of(input)).await;
            let edit = json!({ "id": made["id"], "input": { "name": "Two" } });
            assert_eq!(self.eva(&format!("{kind}Edit"), edit).await, true);
            let mut gone = json!({ "id": made["id"] });
            if kind == "state" {
                gone["into"] = project["states"][0]["id"].clone();
            }
            assert_eq!(self.eva(&format!("{kind}Delete"), gone).await, true);
        }
        let cycle = json!({ "name": "Now", "starts": "2030-02-01", "ends": "2030-02-08" });
        self.eva("cycleCreate", of(cycle)).await
    }

    /// The pull request took the first number.
    pub(super) async fn issues(&mut self, cycle: &Value) {
        let first = json!({ "project": "NOT", "title": "One", "labels": ["bug"], "assignee": "eva",
            "cycle": cycle["id"], "estimate": 2, "due": "2030-02-02", "repo": "eva/notes" });
        self.eva("issueCreate", json!({ "input": first })).await;
        let second = json!({ "project": "NOT", "title": "Two", "parent": "NOT-2" });
        self.eva("issueCreate", json!({ "input": second })).await;
        let edit =
            json!({ "key": "NOT-2", "input": { "category": "started", "addLabels": ["ui"] } });
        self.by("bob", "issueEdit", edit).await;
        let bulk = json!({ "keys": ["NOT-2", "NOT-3"], "change": { "priority": 2 } });
        self.eva("issuesEdit", json!({ "input": bulk })).await;
        let relate = json!({ "key": "NOT-2", "input": { "kind": "blocks", "other": "NOT-3" } });
        self.eva("issueRelate", relate).await;
        let word = |body: &str| json!({ "body": body });
        let say = json!({ "key": "NOT-2", "input": word("@eva look") });
        let said = self.by("bob", "issueCommentCreate", say).await;
        let edit = json!({ "id": said["id"], "input": word("@eva see") });
        self.by("bob", "issueCommentEdit", edit).await;
        for field in ["issueUnfollow", "issueFollow"] {
            assert_eq!(self.eva(field, json!({ "key": "NOT-2" })).await, true);
        }
        let list = self
            .eva("trackerIssues", json!({ "project": "NOT", "limit": 9 }))
            .await;
        assert_eq!(list["issues"].as_array().unwrap().len(), 2);
        let whole = self.eva("trackerIssue", json!({ "key": "NOT-2" })).await;
        assert_eq!(whole["children"][0]["key"], "NOT-3");
        assert_eq!(whole["comments"][0]["body"], "@eva see");
        assert_eq!(whole["relations"][0]["issue"]["key"], "NOT-3");
        self.eva("trackerIssue", json!({ "key": "NOT-3" })).await;
        let inbox = self.eva("trackerInbox", json!({})).await;
        assert!(inbox["items"][0]["issue"]["key"].is_string());
        self.eva("inboxRead", json!({ "input": {} })).await;
        let gone = json!({ "id": whole["relations"][0]["id"] });
        self.eva("issueUnrelate", gone).await;
        self.by("bob", "issueCommentDelete", json!({ "id": said["id"] }))
            .await;
    }

    pub(super) async fn views(&mut self) {
        let view = json!({ "name": "Mine", "query": { "assignee": ["me"] }, "layout": "list", "groupBy": "state" });
        let made = self.eva("viewCreate", json!({ "input": view })).await;
        assert_eq!(made["query"]["assignee"], json!(["me"]));
        let edit = json!({ "id": made["id"], "input": { "shared": true } });
        self.eva("viewEdit", edit).await;
        self.eva("trackerViews", json!({})).await;
        let home = self.eva("trackerHome", json!({})).await;
        assert_ne!(home["projects"][0]["counts"], Value::Null);
        self.eva("viewDelete", json!({ "id": made["id"] })).await;
        self.eva("issueDelete", json!({ "key": "NOT-3" })).await;
        let place = json!({ "key": "NOT" });
        for field in ["projectRepoUnlink", "projectRepoLink"] {
            assert_eq!(self.notes(field, place.clone()).await, true);
        }
        let bob = json!({ "key": "NOT", "login": "bob" });
        self.eva("memberRemove", bob).await;
    }
}
