//! Issues tracked and closed by commits and pull requests: the people, the
//! project, two issues and Jana's inbox.

use super::*;
use serde_json::Value;

/// The box, its scratch folder and the three people of the tracker.
pub(crate) struct Tracker {
    pub(crate) s: Server,
    pub(crate) dir: PathBuf,
    pub(crate) owner: String,
    pub(crate) jana_token: String,
    pub(crate) jana: String,
    pub(crate) eva: String,
}

impl Tracker {
    /// A box with the owner's repository `losos`, Jana a collaborator on it.
    fn start() -> Self {
        let dir = scratch("tracker");
        let s = start(&dir, &[]);
        let owner = format!("token {}", owner_token(&s, r#""all""#, "all"));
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
            "POST",
            "/user/repos",
            &tracker.owner,
            Some(r#"{"name":"losos","private":true,"auto_init":true}"#),
        );
        assert_eq!(status, 201);
        let (status, _) = tracker.call(
            "PUT",
            "/repos/notshared/losos/collaborators/jana",
            &tracker.owner,
            Some(r#"{"permission":"write"}"#),
        );
        assert!(status == 204 || status == 200, "{status}");
        tracker
    }

    /// A call to the API, its answer as JSON.
    pub(crate) fn call(
        &self,
        method: &str,
        path: &str,
        auth: &str,
        body: Option<&str>,
    ) -> (u16, Value) {
        let (status, text) = http(
            self.s.port,
            method,
            &format!("/api/v1{path}"),
            Some(auth),
            body,
        );
        let doc = if text.trim().is_empty() {
            Value::Null
        } else {
            json(&text)
        };
        (status, doc)
    }

    /// The repository's project is made on first ask, keyed after it; a
    /// stranger does not see it.
    pub(crate) fn project(&self) {
        let (status, project) =
            self.call("GET", "/tracker/repos/notshared/losos", &self.jana, None);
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
        let (status, _) = self.call("GET", "/tracker/projects/LOS", &self.eva, None);
        assert_eq!(status, 404);
    }

    /// Two issues; the second mentions Jana and waits on the first.
    pub(crate) fn two_issues(&self) {
        let (status, one) = self.call(
            "POST",
            "/tracker/issues",
            &self.owner,
            Some(
                r#"{"project":"LOS","repo":"notshared/losos","title":"Back up every night","priority":2,"assignee":"jana","labels":["backup"],"due":"2026-11-01"}"#,
            ),
        );
        assert_eq!(status, 201, "{one}");
        assert_eq!(one["key"], "LOS-1");
        assert_eq!(one["state"]["name"], "Todo");
        assert_eq!(one["repo"]["number"], 1);
        assert_eq!(one["labels"][0]["name"], "backup");
        let (status, two) = self.call(
            "POST",
            "/tracker/issues",
            &self.owner,
            Some(
                r#"{"project":"LOS","repo":"notshared/losos","title":"Keep two weeks","body":"@jana once the nightly one works."}"#,
            ),
        );
        assert_eq!(status, 201, "{two}");
        assert_eq!(two["key"], "LOS-2");
        let (status, _) = self.call(
            "POST",
            "/tracker/issues/LOS-1/relations",
            &self.owner,
            Some(r#"{"kind":"blocks","other":"LOS-2"}"#),
        );
        assert_eq!(status, 204);
        let (_, doc) = self.call("GET", "/tracker/issues/LOS-2", &self.jana, None);
        assert_eq!(doc["relations"][0]["kind"], "blocked_by");
        assert_eq!(doc["relations"][0]["issue"]["key"], "LOS-1");
        assert_eq!(doc["subscribed"], true);
        let (status, _) = self.call("GET", "/tracker/issues/LOS-1", &self.eva, None);
        assert_eq!(status, 404);

        // The repository's own issue list shows them under their numbers.
        let (status, list) = self.call("GET", "/repos/notshared/losos/issues", &self.owner, None);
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
    tracker.eva();
}
