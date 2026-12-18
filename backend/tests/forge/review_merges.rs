//! After the review: two branches that conflict, a merge made on a
//! computer, and the code as the pages read it.

use super::review::Review;
use super::*;

impl Review {
    /// Two branches that change the same line: the second cannot merge.
    pub(crate) fn conflicts(&self, main: &Path, bare: &Path) {
        ok(&git(main, &["pull", "-q", "origin", "main"]));
        for (branch, text) in [("left", "Keep a month.\n"), ("right", "Keep a year.\n")] {
            ok(&git(main, &["checkout", "-q", "-b", branch, "main"]));
            let readme = std::fs::read_to_string(main.join("README.md")).unwrap();
            std::fs::write(
                main.join("README.md"),
                readme.replace("Keep two weeks.\n", text),
            )
            .unwrap();
            ok(&git(main, &["commit", "-qam", text.trim()]));
            ok(&git(main, &["push", "-q", "origin", branch]));
        }
        let (_, left) = self.api(
            "POST",
            "/pulls",
            &self.jana,
            Some(r#"{"title":"A month","head":"left","base":"main"}"#),
        );
        let (_, right) = self.api(
            "POST",
            "/pulls",
            &self.jana,
            Some(r#"{"title":"A year","head":"right","base":"main"}"#),
        );
        let (status, _) = self.api(
            "POST",
            &format!("/pulls/{}/merge", left["number"]),
            &self.owner,
            Some(r#"{"style":"squash"}"#),
        );
        assert_eq!(status, 200);
        let squashed = ok(&git(bare, &["log", "-1", "--format=%P%n%s", "main"]));
        assert_eq!(
            squashed.lines().next().unwrap().split_whitespace().count(),
            1
        );
        assert!(squashed.contains("A month (#"));
        let right = format!("/pulls/{}", right["number"]);
        let (_, doc) = self.api("GET", &right, &self.owner, None);
        assert_eq!(doc["mergeable"], false);
        assert_eq!(doc["conflicts"][0], "README.md");
        let merge = format!("{right}/merge");
        let (status, _) = self.api("POST", &merge, &self.owner, Some("{}"));
        assert_eq!(status, 409);
        let fast_forward = Some(r#"{"style":"fast-forward"}"#);
        let (status, _) = self.api("POST", &merge, &self.owner, fast_forward);
        assert_eq!(status, 422);
    }

    /// A merge made on a computer and pushed marks its pull request merged.
    pub(crate) fn merged_on_a_computer(&self, main: &Path) {
        ok(&git(main, &["checkout", "-q", "-b", "small", "main"]));
        std::fs::write(main.join("NOTES.md"), "notes\n").unwrap();
        ok(&git(main, &["add", "NOTES.md"]));
        ok(&git(main, &["commit", "-qm", "Notes"]));
        ok(&git(main, &["push", "-q", "origin", "small"]));
        let (_, small) = self.api(
            "POST",
            "/pulls",
            &self.jana,
            Some(r#"{"title":"Notes","head":"small","base":"main"}"#),
        );
        ok(&git(main, &["fetch", "-q", "origin"]));
        ok(&git(main, &["checkout", "-q", "-B", "main", "origin/main"]));
        ok(&git(main, &["merge", "-q", "--no-edit", "small"]));
        ok(&git(main, &["push", "-q", "origin", "main"]));
        let pull = format!("/pulls/{}", small["number"]);
        let (_, doc) = self.api("GET", &pull, &self.owner, None);
        assert_eq!(doc["merged"], true);
    }

    /// The code as the pages read it.
    pub(crate) fn pages(&self) {
        let (status, tree) = self.api("GET", "/contents", &self.owner, None);
        assert_eq!(status, 200);
        let names: Vec<&str> = tree["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["NOTES.md", "README.md"]);
        let (_, readme) = self.api("GET", "/readme", &self.owner, None);
        assert!(readme["text"].as_str().unwrap().contains("Keep a month."));
        let (status, _) = self.api("GET", "/contents/missing.txt", &self.owner, None);
        assert_eq!(status, 404);
        let (_, branches) = self.api("GET", "/branches", &self.owner, None);
        assert_eq!(branches[0]["name"], "main");
        assert_eq!(branches[0]["default"], true);
        let (_, log) = self.api("GET", "/commits?limit=2", &self.owner, None);
        assert_eq!(log.as_array().unwrap().len(), 2);
    }
}
