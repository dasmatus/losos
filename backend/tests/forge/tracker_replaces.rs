//! `Replaces #12`: the pull request it names closes when the one that says
//! so merges, and when a commit that says so reaches the main branch.

use super::super::*;
use super::Tracker;

impl Tracker {
    /// Jana's second try takes over the first one's issue, and merging it
    /// closes the first with a link to the second.
    pub(crate) fn pull_replaces(&self, work: &Path) {
        Self::branch(work, "first-try", "Restore by hand");
        let first = self.open(self.jana(), "first-try", "Restore by hand", "");
        let card = self.card_of(first);
        Self::branch(work, "second-try", "Restore by itself");
        let words = format!("Replaces #{first}.");
        let second = self.open(self.jana(), "second-try", "Restore by itself", &words);
        let linked = self.wait_for_link(&card, second);
        assert_eq!(linked["closes"], true, "{linked}");
        assert_eq!(self.pull(first)["state"], "open", "nothing merged yet");

        self.merge(second);
        let doc = self.wait_for_closed(first);
        assert_eq!(doc["merged"], false, "{doc}");
        let (_, said) = self.call("repoComments", self.owner(), Self::at(first));
        assert_eq!(
            said[0]["body"],
            format!("Replaced by [#{second}](/repos/notshared/losos/pulls/{second}).")
        );
        assert_eq!(said[0]["user"]["login"], "notshared", "who merged it");
        wait_for_state(self.s(), self.owner(), &card, "Done");
    }

    /// Eva opened neither and owns nothing, so her words close nobody's
    /// pull request, even when the owner merges them. Mending the text later
    /// changes nothing; a commit of Jana's, who opened it, does.
    pub(crate) fn only_its_author_replaces(&self, work: &Path) {
        Self::branch(work, "kept", "Name the disk");
        let kept = self.open(self.jana(), "kept", "Name the disk", "");
        Self::branch(work, "of-eva", "Name the box");
        let words = format!("Replaces #{kept}");
        let hers = self.open(self.eva(), "of-eva", "Name the box", &words);
        let mut mended = Self::at(hers);
        mended["input"] = json!({ "body": format!("{words}.") });
        assert_eq!(self.call("pullEdit", self.owner(), mended).0, 200);
        self.merge(hers);
        self.settled(work, "after-eva");
        assert_eq!(self.pull(kept)["state"], "open", "Eva may not close it");

        ok(&git(work, &["checkout", "-q", "main"]));
        ok(&git(work, &["pull", "-q", "origin", "main"]));
        let message = format!("Name every disk\n\nReplaces #{kept}.");
        ok(&git(
            work,
            &["commit", "-q", "--allow-empty", "-m", &message],
        ));
        ok(&git(work, &["push", "-q", "origin", "main"]));
        let sha = ok(&git(work, &["rev-parse", "HEAD"])).trim().to_string();
        self.wait_for_closed(kept);
        let (_, said) = self.call("repoComments", self.owner(), Self::at(kept));
        let link = format!("[{}](/repos/notshared/losos/commits?sha={sha})", &sha[..7]);
        assert_eq!(said[0]["body"], format!("Replaced by {link}."));
        assert_eq!(said[0]["user"]["login"], "jana");
    }

    /// `CODEOWNERS` names Jana for `/web/`: she is asked about it, marked,
    /// and may replace the owner's change to it, but not one beyond it.
    pub(crate) fn code_owners(&self, work: &Path) {
        ok(&git(work, &["checkout", "-q", "main"]));
        std::fs::create_dir_all(work.join("web")).unwrap();
        std::fs::write(work.join("CODEOWNERS"), "/web/ @jana @eva @nobody\n").unwrap();
        ok(&git(work, &["add", "."]));
        ok(&git(work, &["commit", "-qm", "Say who owns the pages"]));
        ok(&git(work, &["push", "-q", "origin", "main"]));

        Self::branch(work, "web/page", "A page");
        let page = self.open(self.owner(), "web/page", "A page", "");
        let reviewers = self.pull(page)["reviewers"].clone();
        assert_eq!(reviewers.as_array().unwrap().len(), 1, "{reviewers}");
        assert_eq!(reviewers[0]["login"], "jana", "Eva may not push");
        assert_eq!(reviewers[0]["code_owner"], true);
        assert_eq!(reviewers[0]["state"], "requested");
        Self::branch(work, "wider", "Beyond the pages");
        let wider = self.open(self.owner(), "wider", "Beyond the pages", "");
        assert_eq!(self.pull(wider)["reviewers"], json!([]));

        Self::branch(work, "web/better", "A better page");
        let words = format!("Replaces #{page} and #{wider}.");
        let better = self.open(self.jana(), "web/better", "A better page", &words);
        self.merge(better);
        self.wait_for_closed(page);
        self.settled(work, "after-owners");
        assert_eq!(self.pull(wider)["state"], "open", "not Jana's to close");
    }

    /// Wait until the tracker is done with all that happened before: it
    /// takes things in one at a time, and this makes one more.
    fn settled(&self, work: &Path, branch: &str) {
        Self::branch(work, branch, branch);
        let last = self.open(self.jana(), branch, branch, "");
        self.card_of(last);
    }

    fn at(number: i64) -> Value {
        json!({ "owner": "notshared", "repo": "losos", "number": number })
    }

    /// A pushed branch off main with a file of its own.
    fn branch(work: &Path, name: &str, subject: &str) {
        ok(&git(work, &["fetch", "-q", "origin"]));
        ok(&git(
            work,
            &["checkout", "-q", "-B", name, "origin/main", "--no-track"],
        ));
        let file = work.join(format!("{name}.md"));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, subject).unwrap();
        ok(&git(work, &["add", "."]));
        ok(&git(work, &["commit", "-qm", subject]));
        ok(&git(work, &["push", "-q", "origin", name]));
    }

    fn open(&self, auth: &str, head: &str, title: &str, body: &str) -> i64 {
        let input = json!({ "title": title, "body": body, "head": head, "base": "main" });
        let (status, pull) = self.call(
            "pullCreate",
            auth,
            json!({ "owner": "notshared", "repo": "losos", "input": input }),
        );
        assert_eq!(status, 200, "{pull}");
        pull["number"].as_i64().unwrap()
    }

    fn merge(&self, number: i64) {
        let mut given = Self::at(number);
        given["input"] = json!({ "style": "merge" });
        let (status, merged) = self.call("pullMerge", self.owner(), given);
        assert_eq!(status, 200, "{merged}");
    }

    fn pull(&self, number: i64) -> Value {
        let (status, doc) = self.call("pull", self.owner(), Self::at(number));
        assert_eq!(status, 200, "{doc}");
        doc
    }

    /// Ask until `found` has an answer: the tracker works on a thread of
    /// its own.
    fn wait<T>(what: &str, found: impl Fn() -> Option<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(answer) = found() {
                return answer;
            }
            assert!(Instant::now() < deadline, "waited too long for {what}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn wait_for_closed(&self, number: i64) -> Value {
        Self::wait("a pull request to close", || {
            Some(self.pull(number)).filter(|doc| doc["state"] == "closed")
        })
    }

    /// The key of the issue made for a pull request.
    fn card_of(&self, number: i64) -> String {
        let words = format!("Made for pull request #{number}.");
        Self::wait("the pull request's issue", || {
            let (_, list) = self.call(
                "trackerIssues",
                self.owner(),
                json!({ "project": "LOS", "category": "active" }),
            );
            let keys = list["issues"].as_array().unwrap().iter();
            keys.map(|issue| issue["key"].as_str().unwrap().to_string())
                .find(|key| {
                    let given = json!({ "key": key });
                    self.call("trackerIssue", self.owner(), given).1["body"] == words
                })
        })
    }

    fn wait_for_link(&self, key: &str, pull: i64) -> Value {
        Self::wait("the replacement's link", || {
            let (_, doc) = self.call("trackerIssue", self.owner(), json!({ "key": key }));
            let mut links = doc["links"].as_array().unwrap().iter();
            links
                .find(|link| link["kind"] == "pull" && link["target"] == pull.to_string().as_str())
                .cloned()
        })
    }
}
