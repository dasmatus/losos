//! Issues closed by a commit and by a pull request, a sub-issue, and what a
//! reader may do.

use super::tracker::Tracker;
use super::*;

impl Tracker {
    /// Jana's inbox and her list.
    pub(crate) fn inbox(&self) {
        let (_, inbox) = self.call("GET", "/tracker/inbox", &self.jana, None);
        let kinds: Vec<&str> = inbox["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["kind"].as_str().unwrap())
            .collect();
        assert!(
            kinds.contains(&"assigned") && kinds.contains(&"mention"),
            "{kinds:?}"
        );
        assert_eq!(inbox["unread"], 2);
        let (_, mark) = self.call("POST", "/tracker/inbox/read", &self.jana, Some("{}"));
        assert_eq!(mark["unread"], 0);
        let (_, mine) = self.call(
            "GET",
            "/tracker/issues?assignee=me&category=active",
            &self.jana,
            None,
        );
        let keys: Vec<&str> = mine["issues"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["key"].as_str().unwrap())
            .collect();
        assert_eq!(keys, ["LOS-1"]);
        let (status, ics) = http(
            self.s.port,
            "GET",
            "/api/v1/tracker/calendar.ics",
            Some(&self.jana),
            None,
        );
        assert_eq!(status, 200);
        assert!(ics.contains("DTSTART;VALUE=DATE:20261101"), "{ics}");
        assert!(ics.contains("SUMMARY:LOS-1 Back up every night"), "{ics}");
    }

    /// A commit on main that says it fixes LOS-1 closes it, and the
    /// repository's issue with it. Jana's clone.
    pub(crate) fn commit_closes(&self) -> PathBuf {
        let url = format!(
            "http://jana:{}@127.0.0.1:{}/notshared/losos.git",
            self.jana_token, self.s.port
        );
        ok(&git(&self.dir, &["clone", "-q", &url, "jana"]));
        let work = self.dir.join("jana");
        std::fs::write(work.join("backup.sh"), "restic backup /persist\n").unwrap();
        ok(&git(&work, &["add", "backup.sh"]));
        ok(&git(
            &work,
            &["commit", "-qm", "Back up every night\n\nFixes LOS-1."],
        ));
        ok(&git(&work, &["push", "-q", "origin", "main"]));
        let doc = wait_for_state(&self.s, &self.jana, "LOS-1", "Done");
        assert_eq!(doc["links"][0]["kind"], "commit");
        assert_eq!(doc["links"][0]["closes"], true);
        assert!(doc["completedAt"].is_string(), "{doc}");
        let (_, issue) = self.call("GET", "/repos/notshared/losos/issues/1", &self.owner, None);
        assert_eq!(issue["state"], "closed");
        work
    }

    /// A branch named after LOS-2 and a pull request that closes it: In
    /// Review when it opens, Done when it merges.
    pub(crate) fn pull_closes(&self, work: &Path) {
        ok(&git(work, &["checkout", "-q", "-b", "los-2-two-weeks"]));
        std::fs::write(
            work.join("backup.sh"),
            "restic backup /persist\nrestic forget --keep-within 14d\n",
        )
        .unwrap();
        ok(&git(work, &["commit", "-qam", "Keep two weeks"]));
        ok(&git(work, &["push", "-q", "origin", "los-2-two-weeks"]));
        let (status, pr) = self.call(
            "POST",
            "/repos/notshared/losos/pulls",
            &self.jana,
            Some(
                r#"{"title":"Keep two weeks","body":"Closes LOS-2.","head":"los-2-two-weeks","base":"main"}"#,
            ),
        );
        assert_eq!(status, 201, "{pr}");
        let n = pr["number"].as_i64().unwrap();
        assert_eq!(n, 3, "a pull request takes the number after the issues");
        let doc = wait_for_state(&self.s, &self.owner, "LOS-2", "In Review");
        let pull = doc["links"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["kind"] == "pull")
            .unwrap_or_else(|| panic!("no pull link: {doc}"));
        assert_eq!(pull["target"], n.to_string());
        assert_eq!(pull["closes"], true);
        let (status, merged) = self.call(
            "POST",
            &format!("/repos/notshared/losos/pulls/{n}/merge"),
            &self.owner,
            Some(r#"{"style":"merge"}"#),
        );
        assert_eq!(status, 200, "{merged}");
        let doc = wait_for_state(&self.s, &self.owner, "LOS-2", "Done");
        let by: Vec<&str> = doc["activity"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["kind"] == "state")
            .map(|a| a["actor"].as_str().unwrap_or(""))
            .collect();
        assert!(by.contains(&"notshared"), "{doc}");
    }

    /// A sub-issue, then a board's worth of changes in one go.
    pub(crate) fn sub_issue(&self) {
        let (status, child) = self.call(
            "POST",
            "/tracker/issues",
            &self.jana,
            Some(r#"{"project":"LOS","title":"Test a restore","parent":"LOS-2"}"#),
        );
        assert_eq!(status, 201, "{child}");
        assert_eq!(child["key"], "LOS-4");
        assert_eq!(child["parent"]["key"], "LOS-2");
        let (status, _) = self.call(
            "POST",
            "/tracker/issues/bulk",
            &self.jana,
            Some(r#"{"keys":["LOS-4"],"change":{"category":"started","priority":1}}"#),
        );
        assert_eq!(status, 200);
        let (_, doc) = self.call("GET", "/tracker/issues/LOS-4", &self.jana, None);
        assert_eq!(doc["state"]["name"], "In Progress");
        assert_eq!(doc["priority"], 1);
        let (_, parent) = self.call("GET", "/tracker/issues/LOS-2", &self.jana, None);
        assert_eq!(parent["children"][0]["key"], "LOS-4");
    }

    /// Eva may not write to it, nor see it in her lists; given read access,
    /// she may open an issue, but only its words count.
    pub(crate) fn eva(&self) {
        let (status, _) = self.call(
            "PATCH",
            "/tracker/issues/LOS-4",
            &self.eva,
            Some(r#"{"title":"Mine now"}"#),
        );
        assert_eq!(status, 404);
        let (_, hers) = self.call("GET", "/tracker/issues", &self.eva, None);
        assert_eq!(hers["issues"].as_array().unwrap().len(), 0);

        // Given read access, she may open an issue, but only its words count.
        let (status, _) = self.call(
            "PUT",
            "/repos/notshared/losos/collaborators/eva",
            &self.owner,
            Some(r#"{"permission":"read"}"#),
        );
        assert!(status == 204 || status == 200, "{status}");
        let (status, mine) = self.call(
            "POST",
            "/tracker/issues",
            &self.eva,
            Some(
                r#"{"project":"LOS","title":"The restore page is blank","priority":1,"assignee":"eva","labels":["urgent"]}"#,
            ),
        );
        assert_eq!(status, 201, "{mine}");
        assert_eq!(mine["priority"], 0);
        assert!(mine["assignee"].is_null(), "{mine}");
        assert_eq!(mine["labels"].as_array().unwrap().len(), 0);
        assert_eq!(mine["state"]["category"], "unstarted");
        let key = mine["key"].as_str().unwrap();
        let (status, _) = self.call(
            "PATCH",
            &format!("/tracker/issues/{key}"),
            &self.eva,
            Some(r#"{"priority":1}"#),
        );
        assert_eq!(status, 403);
    }
}
