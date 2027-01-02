//! A stand-in for GitHub and the other sites: a git repository on this disk
//! and a curl that answers from files.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The sites, for one test box.
pub(super) struct Site {
    dir: PathBuf,
}

impl Site {
    /// `octo/garden`: `main`, a branch `early` ahead of it, a merged pull
    /// request and an open one from a fork.
    pub(super) fn at(dir: &Path) -> Site {
        let site = Site {
            dir: dir.to_path_buf(),
        };
        let there = dir.join("github/octo/garden.git");
        std::fs::create_dir_all(dir.join("api")).unwrap();
        site.git(&["init", "-q", "-b", "main", "work"]);
        for (branch, message) in [
            ("main", "Dig"),
            ("early", "Plant earlier"),
            ("fork", "Water less"),
        ] {
            if branch != "main" {
                site.git(&["-C", "work", "checkout", "-q", "-B", branch, "main"]);
            }
            std::fs::write(dir.join("work").join(branch), message).unwrap();
            site.git(&["-C", "work", "add", "."]);
            site.git(&["-C", "work", "commit", "-q", "-m", message]);
        }
        let to = there.display().to_string();
        site.git(&["init", "-q", "--bare", &to]);
        site.git(&[
            "-C",
            "work",
            "push",
            "-q",
            &to,
            "main",
            "early",
            "early:refs/pull/2/head",
            "fork:refs/pull/5/head",
            "fork:refs/merge-requests/1/head",
        ]);
        let from = dir.join("github").display().to_string();
        let hosts = [
            "github.com",
            "gitlab.com",
            "bitbucket.org",
            "git.example.org",
        ];
        let hosts = hosts.map(|host| format!("-c url.{from}/.insteadOf=https://{host}/"));
        site.program(
            "git",
            &format!("while [ -e {from}.held ]; do : > {from}.asked; sleep 0.05; done\nexport GIT_ALLOW_PROTOCOL=file\nexec git {} \"$@\"", hosts.join(" ")),
        );
        // The path below api.github.com names the file, `?` and all.
        let answers = dir.join("api").display().to_string();
        site.program(
            "curl",
            &format!(
                "for last; do :; done\ncat >> {answers}.settings\n\
                 if [ -e {answers}.silent ] && case \"$last\" in *issues*) true;; *) false;; esac; then rm {answers}.silent; exit 7; fi\nfile=$(printf %s \"$last\" | sed 's,https://api.github.com/repos/octo/garden,at,; s,https://,,; s,[/?&],_,g')\n\
                 if [ -e \"{answers}/$file\" ]; then cat \"{answers}/$file\"; code=200; else case $file in *page=*) printf '[]'; code=200;; *) code=404;; esac; fi\n\
                 printf '\\n<<losos-outside>>%s' $code"
            ),
        );
        site
    }

    /// The next question about issues gets no answer.
    pub(super) fn fall_silent(&self) {
        std::fs::write(self.dir.join("api.silent"), "").unwrap();
    }

    /// Handing over the code takes until `go_on`.
    pub(super) fn hold(&self) {
        std::fs::write(self.dir.join("github.held"), "").unwrap();
    }

    /// Once the box waits for the code.
    pub(super) async fn asked(&self) {
        while !self.dir.join("github.asked").exists() {
            actix_web::rt::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }

    pub(super) fn go_on(&self) {
        std::fs::remove_file(self.dir.join("github.held")).unwrap();
    }

    fn git(&self, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .current_dir(&self.dir)
            .args(["-c", "user.name=Octo", "-c", "user.email=o@x.y"])
            .args(args)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{args:?}: {said}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }

    fn program(&self, name: &str, script: &str) {
        let path = self.dir.join(name);
        crate::stand_in::StandIn::write(&path, &format!("#!/bin/sh\n{script}\n"));
    }

    /// What GitHub's API answers on `path` of the repository.
    fn says(&self, path: &str, answer: &Value) {
        self.answers(&format!("at{path}"), &answer.to_string());
    }

    /// What is at `address`, which has no `https://`.
    pub(super) fn answers(&self, address: &str, answer: &str) {
        let file = address.replace(['/', '?', '&'], "_");
        std::fs::write(self.dir.join("api").join(file), answer).unwrap();
    }

    pub(super) fn commit(&self, branch: &str) -> String {
        self.git(&["-C", "work", "rev-parse", branch])
    }

    /// Everything a repository like that has to say.
    pub(super) fn fill(&self) {
        let day = |day: u8| format!("2026-01-{day:02}T00:00:00Z");
        let octo = json!({ "login": "octocat" });
        self.says(
            "",
            &json!({ "full_name": "octo/garden", "description": "Beds", "default_branch": "main" }),
        );
        let list = "state=all&sort=created&direction=asc&per_page=100&page=1";
        self.says(&format!("/issues?{list}"), &json!([
            { "number": 1, "title": "Slugs", "body": "Everywhere.", "user": octo, "labels": [{ "name": "pest", "color": "ff0000" }],
              "created_at": day(1), "updated_at": day(2), "closed_at": null },
            { "number": 2, "title": "Plant earlier", "body": "", "user": octo, "pull_request": {},
              "created_at": day(2), "updated_at": day(2), "closed_at": day(4) },
        ]));
        let pull = |number: i64, branch: &str, repo: i64, state: &str, merged: Option<String>| {
            json!({
                "number": number, "title": branch, "body": "Closes #1", "user": octo, "state": state, "draft": false,
                "labels": [{ "name": "pest", "color": "ff0000" }],
                "created_at": day(2), "updated_at": day(5), "closed_at": merged, "merged_at": merged,
                "merge_commit_sha": self.commit("early"),
                "head": { "ref": branch, "sha": self.commit(branch), "repo": { "id": repo } },
                "base": { "ref": "main", "sha": self.commit("main"), "repo": { "id": 1 } },
            })
        };
        // GitHub no longer has the commit the base of this one was at.
        let mut rewritten = pull(3, "early", 1, "closed", Some(day(4)));
        rewritten["base"]["sha"] = json!("a".repeat(40));
        self.says(
            &format!("/pulls?{list}"),
            &json!([
                pull(2, "early", 1, "closed", Some(day(4))),
                rewritten,
                pull(5, "fork", 7, "open", None),
            ]),
        );
        let talk = "sort=created&direction=asc&per_page=100&page=1";
        let on = |number: i64, body: &str| {
            json!({ "issue_url": format!("https://api.github.com/x/issues/{number}"), "body": body, "user": octo,
                    "created_at": day(3), "updated_at": day(3) })
        };
        self.says(
            &format!("/issues/comments?{talk}"),
            &json!([on(1, "Beer traps."), on(5, "Why less?")]),
        );
        let line = |id: i64, to: Option<i64>| {
            json!({ "id": id, "pull_request_url": "https://api.github.com/x/pulls/5", "in_reply_to_id": to,
                    "pull_request_review_id": 9, "path": "fork", "body": "Here.", "user": octo, "side": "RIGHT",
                    "original_line": 1, "original_commit_id": self.commit("fork"), "created_at": day(3) })
        };
        self.says(
            &format!("/pulls/comments?{talk}"),
            &json!([line(30, None), line(31, Some(30))]),
        );
        self.says("/pulls/5/reviews?per_page=100&page=1", &json!([
            { "id": 9, "state": "APPROVED", "body": "Good.", "user": octo, "submitted_at": day(3), "commit_id": self.commit("fork") },
        ]));
        let head = self.commit("fork");
        self.says(
            &format!("/commits/{head}/check-runs?per_page=100&page=1"),
            &json!({
                "check_runs": [{ "name": "ci / test", "status": "completed", "conclusion": "skipped", "details_url": null }],
            }),
        );
        self.says(
            &format!("/commits/{head}/status?per_page=100&page=1"),
            &json!({ "statuses": [
            { "context": "review", "state": "success", "description": "Fine", "target_url": null },
        ] }),
        );
    }
}
