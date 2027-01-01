use super::About;
use crate::import::{Address, Site, Source};
use alloc::format;
use serde_json::json;

fn near(site: Site, host: &str) -> Source {
    Source::new(site, &Address::new(host, "old/name").unwrap())
}

#[test]
fn every_site_describes_a_repository() {
    for (source, record) in [
        (
            near(Site::Github, "github.com"),
            json!({ "full_name": "eva/notes", "description": null, "default_branch": "main", "private": true, "fork": true }),
        ),
        (
            near(Site::Gitlab, "gitlab.com"),
            json!({ "path_with_namespace": "eva/notes", "description": "", "default_branch": "main",
                    "visibility": "internal", "forked_from_project": { "id": 1 } }),
        ),
        (
            near(Site::Bitbucket, "bitbucket.org"),
            json!({ "full_name": "eva/notes", "mainbranch": { "name": "main" }, "is_private": true, "parent": { "x": 1 } }),
        ),
    ] {
        let about = About::read(&source, record).unwrap();
        assert_eq!(about.source().path(), "eva/notes");
        assert_eq!(about.default_branch().as_deref(), Some("main"));
        assert!(about.private() && about.fork() && about.description().is_empty());
    }
    let odd = json!({ "message": "no" });
    assert_eq!(About::read(&near(Site::Github, "github.com"), odd), None);
}

#[test]
fn git_itself_says_which_branch_a_clone_gets() {
    let git = near(Site::Git, "git.example.org");
    let refs = b"001e# service=git-upload-pack\n000001331234 HEAD\0multi_ack symref=HEAD:refs/heads/trunk agent=git/2\n";
    let about = About::from_refs(&git, refs).unwrap();
    assert_eq!(about.default_branch().as_deref(), Some("trunk"));
    assert_eq!(About::from_refs(&git, b"<!doctype html>"), None);
    let empty = b"001e# service=git-upload-pack\n0000";
    let about = About::from_refs(&git, empty).unwrap();
    assert_eq!(*about.default_branch(), None);
}

#[test]
fn a_repository_served_as_plain_files_says_its_branches() {
    let git = near(Site::Git, "git.example.org");
    let commit = "a".repeat(40);
    for (names, branch) in [
        (["refs/heads/early", "refs/heads/master"], Some("master")),
        (["refs/heads/early", "refs/tags/v1"], Some("early")),
        (["refs/tags/v1", "refs/tags/v2"], None),
    ] {
        let listed = names.map(|name| format!("{commit}\t{name}\n")).concat();
        let about = About::from_refs(&git, listed.as_bytes()).unwrap();
        assert_eq!(about.default_branch().as_deref(), branch);
    }
    assert_eq!(About::from_refs(&git, b"a\tb\n"), None);
    assert_eq!(About::from_refs(&git, b""), None);
}
