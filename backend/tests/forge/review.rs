//! A pull request from a marked worktree, reviewed and merged: the people,
//! the worktree and the pull request it opens.

use super::*;
use serde_json::Value;

/// The box, its scratch folder and the two people of the review.
pub(crate) struct Review {
    pub(crate) s: Server,
    pub(crate) dir: PathBuf,
    pub(crate) owner: String,
    pub(crate) jana_token: String,
    pub(crate) jana: String,
}

impl Review {
    /// A box with the owner's repository `app`, Jana a collaborator on it.
    fn start() -> Self {
        let dir = scratch("review");
        let s = start(&dir, &[]);
        let owner = format!("token {}", owner_token(&s, r#""all""#, "all"));
        let jana_token = person_token(&s, "jana");
        let jana = format!("token {jana_token}");
        let review = Review {
            s,
            dir,
            owner,
            jana_token,
            jana,
        };
        let (status, body) = http(
            review.s.port,
            "POST",
            "/api/v1/user/repos",
            Some(&review.owner),
            Some(r#"{"name":"app","private":true,"auto_init":true}"#),
        );
        assert_eq!(status, 201, "{body}");
        let (status, _) = review.api(
            "PUT",
            "/collaborators/jana",
            &review.owner,
            Some(r#"{"permission":"write"}"#),
        );
        assert!(status == 204 || status == 200, "{status}");
        review
    }

    /// A call to the repository's API, its answer as JSON.
    pub(crate) fn api(
        &self,
        method: &str,
        path: &str,
        auth: &str,
        body: Option<&str>,
    ) -> (u16, Value) {
        let (status, text) = http(
            self.s.port,
            method,
            &format!("/api/v1/repos/notshared/app{path}"),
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

    /// The issue made for the pull request, once it is in `category`.
    pub(crate) fn made(&self, category: &str) -> Value {
        for _ in 0..100 {
            let (_, list) = http(
                self.s.port,
                "GET",
                "/api/v1/tracker/issues?q=Back",
                Some(&self.owner),
                None,
            );
            let list = json(&list);
            let found = list["issues"].as_array().and_then(|all| {
                all.iter()
                    .find(|issue| {
                        issue["title"] == "Back up every night"
                            && issue["state"]["category"] == category
                    })
                    .cloned()
            });
            if let Some(issue) = found {
                return issue;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("no {category} issue for the pull request");
    }

    /// Jana works in a worktree her pushes name; her clone and the worktree.
    fn worktree(&self) -> (PathBuf, PathBuf) {
        let url = format!(
            "http://jana:{}@127.0.0.1:{}/notshared/app.git",
            self.jana_token, self.s.port
        );
        let dir = &self.dir;
        ok(&git(dir, &["clone", "-q", &url, "jana"]));
        let main = dir.join("jana");
        ok(&git(
            &main,
            &["worktree", "add", "-q", "-b", "fix-backup", "../wt"],
        ));
        let wt = dir.join("wt");
        ok(&git(
            &main,
            &["config", "extensions.worktreeConfig", "true"],
        ));
        let name = [
            "config",
            "--worktree",
            "push.pushOption",
            "worktree=backup fix",
        ];
        ok(&git(&wt, &name));
        let computer = [
            "config",
            "--worktree",
            "--add",
            "push.pushOption",
            "computer=laptop",
        ];
        ok(&git(&wt, &computer));
        std::fs::write(
            wt.join("README.md"),
            "# app\n\nBack up every night.\nKeep a week.\n",
        )
        .unwrap();
        ok(&git(&wt, &["commit", "-qam", "Back up every night"]));
        ok(&git(&wt, &["push", "-q", "-u", "origin", "fix-backup"]));
        let (status, list) = self.api("GET", "/worktrees", &self.owner, None);
        assert_eq!(status, 200);
        assert_eq!(list[0]["name"], "backup fix");
        assert_eq!(list[0]["computer"], "laptop");
        assert_eq!(list[0]["branch"], "fix-backup");
        assert_eq!(list[0]["owner"]["login"], "jana");
        (main, wt)
    }

    /// She opens a pull request; the same one twice is refused. Its number.
    fn open(&self) -> i64 {
        let new_pr = r#"{"title":"Back up every night","body":"Fixes the backup.","head":"fix-backup","base":"main"}"#;
        let (status, pr) = self.api("POST", "/pulls", &self.jana, Some(new_pr));
        assert_eq!(status, 201, "{pr}");
        let number = pr["number"].as_i64().unwrap();
        assert_eq!(pr["mergeable"], true);
        assert_eq!(pr["ahead_by"], 1);
        // It names no issue, so an issue is made for it, In Review.
        assert_eq!(self.made("started")["state"]["name"], "In Review");
        assert_eq!(pr["worktree"]["name"], "backup fix");
        let (status, _) = self.api("POST", "/pulls", &self.jana, Some(new_pr));
        assert_eq!(status, 409);
        let pulls = format!("/pulls/{number}");
        let (status, files) = self.api("GET", &format!("{pulls}/files"), &self.owner, None);
        assert_eq!(status, 200);
        assert_eq!(files[0]["filename"], "README.md");
        assert_eq!(files[0]["additions"], 3);
        assert!(files[0]["patch"].as_str().unwrap().starts_with("@@ "));
        let (_, commits) = self.api("GET", &format!("{pulls}/commits"), &self.owner, None);
        assert_eq!(commits[0]["subject"], "Back up every night");
        number
    }
}

#[test]
fn a_pull_request_from_a_marked_worktree_is_reviewed_and_merged() {
    let review = Review::start();
    let (main, wt) = review.worktree();
    let number = review.open();
    let old_head = review.ask_for_changes(number);
    let new_head = review.fix_and_approve(number, &wt, &old_head);
    let bare = review.merge(number, &new_head);
    review.conflicts(&main, &bare);
    review.merged_on_a_computer(&main);
    review.pages();
}
