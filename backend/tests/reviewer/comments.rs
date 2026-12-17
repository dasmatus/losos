//! What the review leaves: its line comments, its check on the head commit,
//! and how it answers being asked again, a push, and being turned off.

use super::asked::Bot;
use super::*;

impl Bot {
    /// The box's check on line 4 and the model's finding on line 9; the
    /// model's line 40 is not in the diff and is gone. The first's id.
    pub(crate) fn line_comments(&self, number: i64) -> i64 {
        let path = format!("/pulls/{number}/comments");
        let (_, lines) = self.api("GET", &path, &self.jana, None);
        let lines = lines.as_array().unwrap().clone();
        let at: Vec<(String, i64)> = lines
            .iter()
            .map(|comment| {
                (
                    comment["path"].as_str().unwrap().to_string(),
                    comment["line"].as_i64().unwrap(),
                )
            })
            .collect();
        let expected = vec![("backup.py".to_string(), 4), ("backup.py".to_string(), 9)];
        assert_eq!(at, expected);
        assert!(lines.iter().all(|comment| {
            comment["user"]["login"] == "losos-reviewer" && comment["user"]["is_bot"] == true
        }));
        let text = |index: usize| lines[index]["body"].as_str().unwrap().to_string();
        assert!(text(0).contains("Default to `None`"));
        assert!(text(1).contains("check the result of the copy"));
        lines[0]["id"].as_i64().unwrap()
    }

    /// Progress and the result are on the head commit, for the Checks box;
    /// it was among the reviewers while it worked, and the review answers that.
    pub(crate) fn checks(&self, number: i64, head: &str) {
        let path = format!("/commits/{head}/statuses");
        let (_, statuses) = self.api("GET", &path, &self.jana, None);
        let mine = statuses["statuses"]
            .as_array()
            .unwrap()
            .iter()
            .find(|status| status["context"] == "LosOS Reviewer")
            .cloned()
            .unwrap();
        assert_eq!(mine["state"], "success");
        assert_eq!(mine["description"], "Left 2 comments");
        let files = format!("/repos/notshared/app/pulls/{number}/files");
        assert_eq!(mine["targetUrl"], files);
        let path = format!("/pulls/{number}/ai-review");
        let (_, progress) = self.api("GET", &path, &self.jana, None);
        assert_eq!(progress["state"], "done");
        assert_eq!(progress["filesTotal"], 2);
        assert_eq!(progress["comments"], 2);
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let (_, doc) = self.api("GET", &format!("/pulls/{number}"), &self.jana, None);
            let bot = doc["reviewers"]
                .as_array()
                .and_then(|all| all.iter().find(|who| who["login"] == "losos-reviewer"))
                .cloned()
                .unwrap_or_default();
            if bot["requested"] == false {
                assert_eq!(bot["state"], "commented", "{doc}");
                break;
            }
            assert!(Instant::now() < deadline, "still asked: {doc}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// People answer and resolve its comments like anyone's.
    pub(crate) fn answered(&self, number: i64, first: i64) {
        let (status, _) = self.api(
            "POST",
            &format!("/pulls/{number}/comments"),
            &self.jana,
            Some(&format!(
                r#"{{"in_reply_to":{first},"body":"Right, fixed."}}"#
            )),
        );
        assert_eq!(status, 201);
        let resolve = Some(r#"{"resolved":true}"#);
        let path = format!("/pulls/comments/{first}");
        let (status, resolved) = self.api("PATCH", &path, &self.jana, resolve);
        assert_eq!(status, 200, "{resolved}");
    }

    /// Anyone asks it again, and it reviews the whole pull request again;
    /// a push is reviewed from the last reviewed head.
    pub(crate) fn again(&self, number: i64, work: &Path) {
        let ask = Some(r#"{"reviewers":["losos-reviewer"]}"#);
        let path = format!("/pulls/{number}/requested_reviewers");
        let (status, doc) = self.api("POST", &path, &self.jana, ask);
        assert_eq!(status, 200, "{doc}");
        let reviews = self.wait_done(number, 2);
        let body = reviews[1]["body"].as_str().unwrap();
        assert!(!body.contains("since the last review"));
        std::fs::write(work.join("BACKUP.md"), "Runs every night at two.\n").unwrap();
        git(work, &["commit", "-qam", "Say when"]);
        git(work, &["push", "-q"]);
        let reviews = self.wait_done(number, 3);
        let body = reviews[2]["body"].as_str().unwrap();
        assert!(
            body.contains("These are the commits pushed since the last review."),
            "{body}"
        );
        assert!(body.contains("looked at 1 of 1 changed file"), "{body}");
    }

    /// Every question was kept to the builder's context size and to
    /// loopback; turned off, a push gets no review.
    pub(crate) fn turned_off(&self, number: i64, work: &Path) {
        let all = self.asked.lock().unwrap().clone();
        assert!(all.iter().all(|asked| asked["options"]["num_ctx"] == 12288));
        let asked_before = all.len();
        let off = Some(r#"{"enabled":false}"#);
        let (status, _) = self.api("PUT", "/ai-review", &self.owner, off);
        assert_eq!(status, 200);
        std::fs::write(work.join("BACKUP.md"), "Runs every night at three.\n").unwrap();
        git(work, &["commit", "-qam", "Later"]);
        git(work, &["push", "-q"]);
        std::thread::sleep(Duration::from_secs(2));
        let path = format!("/pulls/{number}/ai-review");
        let (_, progress) = self.api("GET", &path, &self.jana, None);
        assert_ne!(progress["state"], "queued");
        assert_ne!(progress["state"], "reviewing");
        assert_eq!(self.asked.lock().unwrap().len(), asked_before);
        let ask = Some(r#"{"reviewers":["losos-reviewer"]}"#);
        let path = format!("/pulls/{number}/requested_reviewers");
        let (status, _) = self.api("POST", &path, &self.jana, ask);
        assert_eq!(status, 422, "it cannot be asked while it is off");
    }
}
