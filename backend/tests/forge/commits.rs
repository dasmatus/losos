//! One commit with its changes, and a branch taken back to it.

use super::*;

/// A public repository with three commits on `main`, and who asks about it.
struct Garden {
    server: Server,
    dir: PathBuf,
    owner: String,
}

impl Garden {
    fn planted(at: &str) -> Garden {
        let dir = scratch(at);
        let server = start(&dir, &["--push-create"]);
        let owner = owner_token(&server, &["all"], "laptop");
        let garden = Garden { server, dir, owner };
        let work = garden.work();
        ok(&git(&garden.dir, &["init", "-q", "-b", "main", "work"]));
        for (text, message) in [
            ("beans\n", "Beans"),
            ("beans\npeas\n", "Peas"),
            ("", "Nothing"),
        ] {
            std::fs::write(work.join("beds"), text).unwrap();
            ok(&git(&work, &["add", "."]));
            ok(&git(&work, &["commit", "-qm", message]));
        }
        garden.push("main");
        let public = json!({ "input": { "private": false } });
        assert_eq!(garden.owner("repoEdit", public).0, 200);
        garden
    }

    fn work(&self) -> PathBuf {
        self.dir.join("work")
    }

    fn push(&self, branch: &str) {
        let port = self.server.port;
        let to = format!(
            "http://notshared:{}@127.0.0.1:{port}/notshared/garden.git",
            self.owner
        );
        ok(&git(&self.work(), &["push", "-q", &to, branch]));
    }

    fn commit(&self, rev: &str) -> String {
        ok(&git(&self.work(), &["rev-parse", rev]))
            .trim()
            .to_string()
    }

    fn by(&self, token: &str, field: &str, mut given: Value) -> (u16, Value) {
        given["owner"] = json!("notshared");
        given["repo"] = json!("garden");
        ask(
            self.server.port,
            field,
            Some(&format!("token {token}")),
            given,
        )
    }

    fn owner(&self, field: &str, given: Value) -> (u16, Value) {
        self.by(&self.owner, field, given)
    }

    fn back(&self, token: &str, sha: &str, branch: &str, saw: &str) -> (u16, Value) {
        let input = json!({ "branch": branch, "head_commit_id": saw });
        self.by(
            token,
            "commitRestore",
            json!({ "sha": sha, "input": input }),
        )
    }

    fn files(&self, branch: &str) -> String {
        let (status, file) = self.owner("contents", json!({ "path": "beds", "ref": branch }));
        assert_eq!(status, 200, "{file}");
        file["text"].as_str().unwrap().to_string()
    }
}

#[test]
fn a_commit_shows_what_it_changed_and_how_far_the_branch_moved_on() {
    let garden = Garden::planted("commit-page");
    let (first, second, head) = (
        garden.commit("main~2"),
        garden.commit("main~1"),
        garden.commit("main"),
    );
    let (status, page) = garden.owner("commit", json!({ "sha": second[..7] }));
    assert_eq!(status, 200, "{page}");
    assert_eq!(page["sha"], second.as_str());
    assert_eq!(page["subject"], "Peas");
    assert_eq!(page["parents"], json!([first]));
    assert_eq!(page["files"][0]["filename"], "beds");
    assert_eq!(page["files"][0]["additions"], 1);
    assert_eq!(
        page["branch"],
        json!({ "name": "main", "sha": head, "ahead_by": 1 })
    );

    // The first commit has no parent: all of its files are new.
    let (_, page) = garden.owner("commit", json!({ "sha": first }));
    assert_eq!(page["parents"], json!([]));
    assert_eq!(page["files"][0]["status"], "added");
    assert_eq!(page["branch"]["ahead_by"], 2);

    // A branch without the commit is not one to take back to it.
    ok(&git(&garden.work(), &["branch", "old", "main~2"]));
    garden.push("old");
    let (_, page) = garden.owner("commit", json!({ "sha": second, "ref": "old" }));
    assert_eq!(page["branch"], json!(null));

    for wrong in ["0123456789", "main", "--all"] {
        let (status, said) = garden.owner("commit", json!({ "sha": wrong }));
        assert_eq!(status, 404, "{wrong}: {said}");
    }
}

#[test]
fn a_branch_goes_back_to_a_commit_and_keeps_what_came_after() {
    let garden = Garden::planted("commit-back");
    let (second, head) = (garden.commit("main~1"), garden.commit("main"));
    let owner = garden.owner.clone();
    let (status, made) = garden.back(&owner, &second, "main", &head);
    assert_eq!(status, 200, "{made}");
    assert_eq!(
        made["subject"],
        format!("Go back to {}: Peas", &second[..7])
    );
    assert_eq!(garden.files("main"), "beans\npeas\n");
    let (_, log) = garden.owner("commits", json!({}));
    assert_eq!(log.as_array().unwrap().len(), 4);
    assert_eq!(log[0]["sha"], made["sha"]);
    assert_eq!(log[1]["sha"], head.as_str());

    // The page that asked is out of date now, and there is nothing to undo.
    assert_eq!(garden.back(&owner, &second, "main", &head).0, 409);
    let now = made["sha"].as_str().unwrap();
    assert_eq!(garden.back(&owner, &second, "main", now).0, 422);
    // And the later commit is still there to go to.
    let (status, made) = garden.back(&owner, &head, "main", now);
    assert_eq!(status, 200, "{made}");
    assert_eq!(garden.files("main"), "");
}

#[test]
fn only_a_commit_of_the_branch_and_only_a_person_who_may_push() {
    let garden = Garden::planted("commit-rights");
    let (first, head) = (garden.commit("main~2"), garden.commit("main"));
    ok(&git(&garden.work(), &["branch", "old", "main~2"]));
    garden.push("old");
    let owner = garden.owner.clone();
    assert_eq!(garden.back(&owner, &head, "old", &first).0, 422);
    assert_eq!(garden.back(&owner, &first, "gone", &first).0, 404);

    let jana = person_token(&garden.server, "jana");
    let (status, page) = garden.by(&jana, "commit", json!({ "sha": first }));
    assert_eq!(status, 200, "{page}");
    assert_eq!(garden.back(&jana, &first, "main", &head).0, 403);
    let read = owner_token(&garden.server, &["read:repository"], "read");
    assert_eq!(garden.back(&read, &first, "main", &head).0, 403);
    assert_eq!(garden.files("main"), "");
}

#[test]
fn a_pull_request_follows_its_branch_back() {
    let garden = Garden::planted("commit-pull");
    ok(&git(&garden.work(), &["checkout", "-qb", "more"]));
    for text in ["leeks\n", "leeks\nkale\n"] {
        std::fs::write(garden.work().join("beds"), text).unwrap();
        ok(&git(&garden.work(), &["commit", "-qam", text.trim()]));
    }
    garden.push("more");
    let input = json!({ "title": "More", "head": "more", "base": "main" });
    let (status, pull) = garden.owner("pullCreate", json!({ "input": input }));
    assert_eq!(status, 200, "{pull}");
    let owner = garden.owner.clone();
    let (status, made) = garden.back(
        &owner,
        &garden.commit("more~1"),
        "more",
        &garden.commit("more"),
    );
    assert_eq!(status, 200, "{made}");
    let (_, pull) = garden.owner("pull", json!({ "number": pull["number"] }));
    assert_eq!(pull["head"]["sha"], made["sha"]);
}
