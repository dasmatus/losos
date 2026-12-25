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
            "pullCreate",
            self.jana(),
            json!({ "input": { "title": "A month", "head": "left", "base": "main" } }),
        );
        let (_, right) = self.api(
            "pullCreate",
            self.jana(),
            json!({ "input": { "title": "A year", "head": "right", "base": "main" } }),
        );
        let (status, _) = self.api(
            "pullMerge",
            self.owner(),
            json!({ "number": left["number"], "input": { "style": "squash" } }),
        );
        assert_eq!(status, 200);
        let squashed = ok(&git(bare, &["log", "-1", "--format=%P%n%s", "main"]));
        assert_eq!(
            squashed.lines().next().unwrap().split_whitespace().count(),
            1
        );
        assert!(squashed.contains("A month (#"));
        let number = &right["number"];
        let (_, doc) = self.api("pull", self.owner(), json!({ "number": number }));
        assert_eq!(doc["mergeable"], false);
        assert_eq!(doc["conflicts"][0], "README.md");
        let (status, _) = self.api(
            "pullMerge",
            self.owner(),
            json!({ "number": number, "input": {} }),
        );
        assert_eq!(status, 409);
        let (status, _) = self.api(
            "pullMerge",
            self.owner(),
            json!({ "number": number, "input": { "style": "fast-forward" } }),
        );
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
            "pullCreate",
            self.jana(),
            json!({ "input": { "title": "Notes", "head": "small", "base": "main" } }),
        );
        ok(&git(main, &["fetch", "-q", "origin"]));
        ok(&git(main, &["checkout", "-q", "-B", "main", "origin/main"]));
        ok(&git(main, &["merge", "-q", "--no-edit", "small"]));
        ok(&git(main, &["push", "-q", "origin", "main"]));
        let (_, doc) = self.api("pull", self.owner(), json!({ "number": small["number"] }));
        assert_eq!(doc["merged"], true);
    }

    /// The code as the pages read it.
    pub(crate) fn pages(&self) {
        let (status, tree) = self.api("rootFolder", self.owner(), json!({}));
        assert_eq!(status, 200);
        let names: Vec<&str> = tree["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["NOTES.md", "README.md"]);
        let (_, readme) = self.api("readme", self.owner(), json!({}));
        assert!(readme["text"].as_str().unwrap().contains("Keep a month."));
        let (status, _) = self.api("contents", self.owner(), json!({ "path": "missing.txt" }));
        assert_eq!(status, 404);
        let (_, branches) = self.api("branches", self.owner(), json!({}));
        assert_eq!(branches[0]["name"], "main");
        assert_eq!(branches[0]["default"], true);
        let (_, log) = self.api("commits", self.owner(), json!({ "limit": 2 }));
        assert_eq!(log.as_array().unwrap().len(), 2);
    }
}
