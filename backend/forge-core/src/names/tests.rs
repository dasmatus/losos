use super::{Longest, Names};

#[test]
fn owners_are_plain_names_and_never_a_page() {
    assert!(Names::owner("notshared").is_ok());
    assert!(Names::owner("Jana.Novak_2").is_ok());
    assert!(Names::owner("").is_err());
    assert!(Names::owner(".hidden").is_err());
    assert!(Names::owner("-flag").is_err());
    assert!(Names::owner("a/b").is_err());
    assert!(Names::owner("a..b").is_err());
    assert!(Names::owner("ján").is_err());
    assert!(Names::owner("settings").is_err());
    assert!(Names::owner("API").is_err());
    assert!(Names::owner(&"a".repeat(Longest::Owner.chars() + 1)).is_err());
}

#[test]
fn repositories_lose_their_git_suffix_first() {
    assert_eq!(Names::strip_git("losos-config.git"), "losos-config");
    assert_eq!(Names::strip_git("losos-config"), "losos-config");
    assert!(Names::repo("losos-config").is_ok());
    assert!(Names::repo("dots.in.name").is_ok());
    assert!(Names::repo("x.git").is_err());
    assert!(Names::repo("notes.wiki").is_err());
    assert!(Names::repo("notes.Wiki").is_err());
    assert_eq!(
        Names::wiki_of(Names::strip_git("notes.wiki.git")),
        Some("notes")
    );
    assert_eq!(Names::wiki_of("Notes.WIKI"), Some("Notes"));
    assert_eq!(Names::wiki_of("notes"), None);
    assert_eq!(Names::wiki_of("wiki"), None);
    assert!(Names::repo("..").is_err());
    assert!(Names::repo("../etc").is_err());
    assert!(Names::repo("settings").is_err());
    assert!(Names::repo("a b").is_err());
}

#[test]
fn branches_cannot_be_options_or_revision_syntax() {
    for good in ["main", "feature/login", "v1.2", "fix_7"] {
        assert!(Names::branch(good).is_ok(), "{good}");
    }
    for bad in [
        "", "-f", "a..b", "x@{1}", "@", "a b", "x~1", "x^", "a:b", "x.lock", "/x", "x/", ".hidden",
        "a/.b",
    ] {
        assert!(Names::branch(bad).is_err(), "{bad}");
    }
}

#[test]
fn an_ending_needs_a_name_in_front_of_it() {
    assert!(Names::branch("feature/x.LOCK").is_err());
    assert!(Names::branch("feature.lock/x").is_ok());
    assert!(Names::repo("a.GIT").is_err());
    assert!(Names::repo("git").is_ok());
}
