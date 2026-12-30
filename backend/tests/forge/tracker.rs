//! Issues tracked and closed by commits and pull requests: the people, the
//! project, two issues and Jana's inbox.

use super::*;

mod tracker_replaces;

/// The box, its scratch folder and the three people of the tracker.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Tracker {
    s: Server,
    dir: PathBuf,
    owner: String,
    jana_token: String,
    jana: String,
    eva: String,
}

impl Tracker {
    /// A box with the owner's repository `losos`, Jana a collaborator on it.
    fn start() -> Self {
        let dir = scratch("tracker");
        let s = start(&dir, &[]);
        let owner = format!("token {}", owner_token(&s, &["all"], "all"));
        let jana_token = person_token(&s, "jana");
        let jana = format!("token {jana_token}");
        let eva = format!("token {}", person_token(&s, "eva"));
        let tracker = Tracker {
            s,
            dir,
            owner,
            jana_token,
            jana,
            eva,
        };
        let (status, _) = tracker.call(
            "repoCreate",
            &tracker.owner,
            json!({ "input": { "name": "losos", "private": true, "auto_init": true } }),
        );
        assert_eq!(status, 200);
        let (status, _) = tracker.call(
            "collaboratorSet",
            &tracker.owner,
            json!({
                "owner": "notshared",
                "repo": "losos",
                "login": "jana",
                "input": { "permission": "write" },
            }),
        );
        assert!(status == 200, "{status}");
        tracker
    }

    /// A field of LosOS Repos.
    pub(crate) fn call(&self, field: &str, auth: &str, given: Value) -> (u16, Value) {
        ask(self.s.port, field, Some(auth), given)
    }

    /// The repository's project is made on first ask, keyed after it; a
    /// stranger does not see it.
    pub(crate) fn project(&self) {
        let (status, project) = self.call(
            "repoProject",
            &self.jana,
            json!({ "owner": "notshared", "repo": "losos" }),
        );
        assert_eq!(status, 200, "{project}");
        assert_eq!(project["key"], "LOS");
        assert_eq!(project["permission"], "write");
        let names: Vec<&str> = project["states"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "Backlog",
                "Todo",
                "In Progress",
                "In Review",
                "Done",
                "Canceled"
            ]
        );
        let (status, _) = self.call("project", &self.eva, json!({ "key": "LOS" }));
        assert_eq!(status, 404);
    }

    /// Two issues; the second mentions Jana and waits on the first.
    pub(crate) fn two_issues(&self) {
        let (status, one) = self.call(
            "issueCreate",
            &self.owner,
            json!({
                "input": {
                    "project": "LOS",
                    "repo": "notshared/losos",
                    "title": "Back up every night",
                    "priority": 2,
                    "assignee": "jana",
                    "labels": ["backup"],
                    "due": "2026-11-01",
                },
            }),
        );
        assert_eq!(status, 200, "{one}");
        assert_eq!(one["key"], "LOS-1");
        assert_eq!(one["state"]["name"], "Todo");
        assert_eq!(one["repo"]["number"], 1);
        assert_eq!(one["labels"][0]["name"], "backup");
        let (status, two) = self.call(
            "issueCreate",
            &self.owner,
            json!({
                "input": {
                    "project": "LOS",
                    "repo": "notshared/losos",
                    "title": "Keep two weeks",
                    "body": "@jana once the nightly one works.",
                },
            }),
        );
        assert_eq!(status, 200, "{two}");
        assert_eq!(two["key"], "LOS-2");
        let (status, _) = self.call(
            "issueRelate",
            &self.owner,
            json!({ "key": "LOS-1", "input": { "kind": "blocks", "other": "LOS-2" } }),
        );
        assert_eq!(status, 200);
        let (_, doc) = self.call("trackerIssue", &self.jana, json!({ "key": "LOS-2" }));
        assert_eq!(doc["relations"][0]["kind"], "blocked_by");
        assert_eq!(doc["relations"][0]["issue"]["key"], "LOS-1");
        assert_eq!(doc["subscribed"], true);
        let (status, _) = self.call("trackerIssue", &self.eva, json!({ "key": "LOS-1" }));
        assert_eq!(status, 404);

        // The repository's own issue list shows them under their numbers.
        let (status, list) = self.call(
            "repoIssues",
            &self.owner,
            json!({ "owner": "notshared", "repo": "losos" }),
        );
        assert_eq!(status, 200);
        assert_eq!(list.as_array().unwrap().len(), 2);
    }
}

#[test]
fn issues_are_tracked_and_closed_by_commits_and_pull_requests() {
    let tracker = Tracker::start();
    tracker.project();
    tracker.two_issues();
    tracker.inbox();
    let work = tracker.commit_closes();
    tracker.pull_closes(&work);
    tracker.sub_issue();
    tracker.eva_is_kept_out();
    tracker.pull_replaces(&work);
    tracker.only_its_author_replaces(&work);
    tracker.code_owners(&work);
}
