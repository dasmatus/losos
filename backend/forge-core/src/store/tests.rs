use super::{Direction, Mirror};

#[test]
fn a_store_is_named_after_its_repository() {
    assert_eq!(Mirror::beside("notes.git"), "notes.speedrun");
    assert_eq!(Mirror::beside("notes.wiki.git"), "notes.wiki.speedrun");
    assert_eq!(Mirror::beside(""), ".speedrun");
}

#[test]
fn the_servers_git_comes_first() {
    assert_eq!(Mirror::tool_path(Some("/git/bin"), "/bin"), "/git/bin:/bin");
    assert_eq!(Mirror::tool_path(Some(""), "/bin"), "/bin");
    assert_eq!(Mirror::tool_path(None, "/bin"), "/bin");
}

#[test]
fn a_failure_names_the_way_and_the_repository() {
    assert_eq!(
        Mirror::failure(Direction::Export, "/r/a.git", "no store\n"),
        "speedrun mirror export /r/a.git failed: no store"
    );
}
