//! What a reader may do with a project's issues.

use serde_json::json;

use super::tracker::Tracker;

impl Tracker {
    /// Eva may not write to it, nor see it in her lists; given read access,
    /// she may open an issue, but only its words count.
    pub(crate) fn eva_is_kept_out(&self) {
        let (status, _) = self.call(
            "issueEdit",
            self.eva(),
            json!({ "key": "LOS-4", "input": { "title": "Mine now" } }),
        );
        assert_eq!(status, 404);
        let (_, hers) = self.call("trackerIssues", self.eva(), json!({}));
        assert_eq!(hers["issues"].as_array().unwrap().len(), 0);

        // Given read access, she may open an issue, but only its words count.
        let (status, _) = self.call(
            "collaboratorSet",
            self.owner(),
            json!({
                "owner": "notshared",
                "repo": "losos",
                "login": "eva",
                "input": { "permission": "read" },
            }),
        );
        assert!(status == 200, "{status}");
        let (status, mine) = self.call(
            "issueCreate",
            self.eva(),
            json!({
                "input": {
                    "project": "LOS",
                    "title": "The restore page is blank",
                    "priority": 1,
                    "assignee": "eva",
                    "labels": ["urgent"],
                },
            }),
        );
        assert_eq!(status, 200, "{mine}");
        assert_eq!(mine["priority"], 0);
        assert!(mine["assignee"].is_null(), "{mine}");
        assert_eq!(mine["labels"].as_array().unwrap().len(), 0);
        assert_eq!(mine["state"]["category"], "unstarted");
        let key = mine["key"].as_str().unwrap();
        let (status, _) = self.call(
            "issueEdit",
            self.eva(),
            json!({ "key": key, "input": { "priority": 1 } }),
        );
        assert_eq!(status, 403);
    }
}
