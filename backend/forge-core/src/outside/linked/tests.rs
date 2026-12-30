use super::{GithubFile, Linked};

fn on_github(url: &str) -> Option<(String, String)> {
    let file: GithubFile = Linked::parse(url)?.on_github()?;
    Some((file.commit().clone(), file.path().clone()))
}

use alloc::string::{String, ToString};

#[test]
fn only_web_addresses() {
    for url in ["https://example.org/a.png", "http://example.org/a.png?b=1"] {
        assert_eq!(Linked::parse(url).unwrap().url(), url);
    }
    let long = alloc::format!("https://example.org/{}", "a".repeat(Linked::longest()));
    for url in [
        "file:///etc/passwd",
        "ftp://a/b.png",
        "/a.png",
        "https://a/b c.png",
        "",
        &long,
    ] {
        assert_eq!(Linked::parse(url), None, "{url}");
    }
}

#[test]
fn it_is_read_only_when_somebody_wrote_it() {
    let linked = Linked::parse("https://example.org/a.png?w=1&h=2").unwrap();
    assert!(linked.is_in("![a](https://example.org/a.png?w=1&h=2)"));
    assert!(linked.is_in("<img src=\"https://example.org/a.png?w=1&amp;h=2\">"));
    assert!(!linked.is_in("![a](https://example.org/a.png?w=1)"));
}

#[test]
fn a_commits_file_on_github() {
    let found = Some(("1a2b3c4".to_string(), "docs/a b.png".to_string()));
    for url in [
        "https://raw.githubusercontent.com/dasmatus/losos/1a2b3c4/docs/a%20b.png",
        "https://github.com/dasmatus/losos/raw/1A2B3C4/docs/a%20b.png",
        "https://github.com/dasmatus/losos/blob/1a2b3c4/docs/a%20b.png?raw=true",
    ] {
        assert_eq!(on_github(url), found, "{url}");
    }
    for url in [
        "https://raw.githubusercontent.com/dasmatus/losos/main/a.png",
        "https://raw.githubusercontent.com/dasmatus/losos/1a2b3c4/%2e%2e/a.png",
        "https://raw.githubusercontent.com/dasmatus/losos/1a2b3c4/a%2",
        "https://github.com/dasmatus/losos/pull/1a2b3c4/a.png",
        "https://example.org/dasmatus/losos/1a2b3c4/a.png",
        "https://raw.githubusercontent.com/dasmatus",
    ] {
        assert_eq!(on_github(url), None, "{url}");
    }
}
