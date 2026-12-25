use super::*;

fn worktree() -> Worktree {
    Worktree::build()
        .id(3)
        .repo_id(1)
        .owner("matus".into())
        .computer("laptop".into())
        .name("fix".into())
        .branch("fix-backup".into())
        .head("aaa".into())
        .updated("2026-01-01T00:00:00Z".into())
        .done()
}

#[test]
fn a_worktree_says_whether_its_branch_moved_on() {
    let shown = worktree().json(Some("bbb"));
    assert_eq!(shown["owner"]["login"], "matus");
    assert_eq!(shown["branch_exists"], true);
    assert_eq!(shown["behind_branch"], true);
    assert_eq!(worktree().json(Some("aaa"))["behind_branch"], false);
    let gone = worktree().json(None);
    assert_eq!(gone["branch_exists"], false);
    assert_eq!(gone["behind_branch"], false);
}

#[test]
fn its_owner_or_an_administrator_forgets_it() {
    assert!(worktree().may_be_forgotten_by("matus", Permission::Read));
    assert!(worktree().may_be_forgotten_by("jana", Permission::Admin));
    assert!(!worktree().may_be_forgotten_by("jana", Permission::Write));
}
