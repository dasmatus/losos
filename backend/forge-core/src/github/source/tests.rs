use super::Source;
use crate::github::Page;

fn read(address: &str) -> Option<std::string::String> {
    Source::parse(address).map(|source| source.clone_url())
}

#[test]
fn an_address_is_taken_however_it_is_written() {
    for address in [
        "https://github.com/dasmatus/losos",
        "https://github.com/dasmatus/losos.git",
        "https://github.com/dasmatus/losos/pull/12?tab=files#top",
        " github.com/dasmatus/losos/ ",
        "git@github.com:dasmatus/losos.git",
        "ssh://git@github.com/dasmatus/losos",
        "dasmatus/losos",
    ] {
        let whole = "https://github.com/dasmatus/losos.git";
        assert_eq!(read(address).as_deref(), Some(whole), "{address}");
    }
}

#[test]
fn nothing_else_is() {
    for address in [
        "",
        "losos",
        "https://gitlab.com/dasmatus/losos",
        "https://github.com/dasmatus",
        "https://github.com/das matus/losos",
        "dasmatus/..",
        "das@matus/losos",
        "-/../losos",
    ] {
        assert_eq!(read(address), None, "{address}");
    }
}

#[test]
fn a_token_is_letters_and_digits() {
    assert!(Source::takes_token("ghp_0123456789abcdefghij"));
    assert!(!Source::takes_token("short"));
    assert!(!Source::takes_token("ghp_0123456789\"\nurl = \"x\""));
}

#[test]
fn the_paths_of_the_api() {
    let source = Source::parse("eva/notes").unwrap();
    assert_eq!(Page::About.path(&source), "/repos/eva/notes");
    assert_eq!(
        Page::Pulls(3).path(&source),
        "/repos/eva/notes/pulls?state=all&sort=created&direction=asc&per_page=100&page=3"
    );
    assert_eq!(
        Page::CheckRuns("abc", 1).path(&source),
        "/repos/eva/notes/commits/abc/check-runs?per_page=100&page=1"
    );
    assert_eq!(
        Page::number_in("https://api.github.com/repos/a/b/issues/12"),
        Some(12)
    );
}
