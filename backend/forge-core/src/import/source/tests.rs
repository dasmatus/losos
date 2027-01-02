use super::{Site, Source};
use crate::import::Address;
use crate::outside::Answer;

fn at(site: Site, address: &str) -> Source {
    Source::new(site, &Address::parse(address).unwrap())
}

#[test]
fn a_page_of_a_repository_names_it() {
    let github = at(Site::Github, "https://github.com/eva/notes.git/pull/12");
    assert_eq!(github.clone_url(), "https://github.com/eva/notes.git");
    let github = at(Site::Github, "https://github.com/eva/notes/pull/12");
    assert_eq!(github.clone_url(), "https://github.com/eva/notes.git");
    assert_eq!(
        (github.text().as_str(), github.name()),
        ("eva/notes", "notes")
    );
    let gitlab = at(Site::Gitlab, "https://gitlab.com/a/b/notes.git");
    assert_eq!(gitlab.api("/x"), "https://gitlab.com/api/v4/x");
    assert_eq!(gitlab.text(), "gitlab.com/a/b/notes");
    let git = at(Site::Git, "https://git.example.org/pub/scm/notes.git");
    assert_eq!(git.clone_url(), "https://git.example.org/pub/scm/notes.git");
    assert_eq!(git.name(), "notes");
}

#[test]
fn a_host_shows_what_it_is() {
    let is =
        |site: Site, status: u16, body: &str| site.is_shown_by(&Answer::of(status, body.into()));
    assert!(is(Site::Forgejo, 200, "{\"version\":\"15.0.1\"}"));
    assert!(is(Site::Gitlab, 401, "{\"message\":\"401 Unauthorized\"}"));
    assert!(!is(Site::Forgejo, 404, "{\"message\":\"no\"}"));
    assert!(!is(Site::Gitlab, 200, "<!doctype html>"));
    assert!(!is(Site::Git, 200, "{\"version\":\"1\"}"));
}

#[test]
fn people_keep_the_name_of_their_site() {
    for (site, address, name) in [
        (Site::Github, "https://github.com/a/b", "eva@github"),
        (Site::Forgejo, "https://codeberg.org/a/b", "eva@codeberg"),
        (Site::Gitlab, "https://git.x.org/a/b", "eva@git.x.org"),
    ] {
        assert_eq!(at(site, address).somebody("eva"), name);
    }
    assert_eq!(Source::called_in("eva/notes"), "GitHub");
    assert_eq!(Source::called_in("gitlab.com/a/b/notes"), "GitLab");
    assert_eq!(Source::called_in("git.x.org/notes"), "git.x.org");
}

#[test]
fn what_comes_over_the_line_is_checked_again() {
    let read = |site: &str, host: &str, path: &str| -> bool {
        let source = serde_json::json!({ "site": site, "host": host, "path": path });
        let source: Source = serde_json::from_value(source).unwrap();
        source.is_sound()
    };
    assert!(read("github", "github.com", "eva/notes"));
    assert!(read("git", "git.example.org:8443", "notes"));
    assert!(!read("github", "evil.example", "eva/notes"));
    assert!(!read("git", "localhost", "notes"));
    assert!(!read("git", "x.org/a?b=", "notes"));
    assert!(!read("git", "x.org", "a/../b"));
    assert!(!read("git", "x.org", "--upload-pack=x"));
}
