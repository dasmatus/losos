use super::Commit;
use alloc::format;

#[test]
fn a_log_is_read_commit_by_commit() {
    let out =
        "aa\x1fEva\x1feva@box\x1f2026-01-02T03:04:05+01:00\x1fAdd beans\x1fWhy\n\nnot\n\x1e\n\
                   bb\x1fJan\x1fjan@box\x1f2026-01-01T00:00:00Z\x1fStart\x1f\x1e\n";
    let log = Commit::parse_log(out);
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].subject, "Add beans");
    assert_eq!(log[0].body, "Why\n\nnot");
    assert_eq!((&*log[1].sha, &*log[1].body), ("bb", ""));
    assert_eq!(Commit::parse_log("").len(), 0);
}

#[test]
fn a_range_starts_where_it_is_told_to() {
    assert_eq!(Commit::log_args(Some("a"), "b", 5)[3], "a..b");
    assert_eq!(Commit::log_args(None, "b", 5)[3], "b");
    assert_eq!(Commit::log_args(None, "b", 5)[1], "--max-count=5");
}

#[test]
fn a_name_is_a_branch_unless_it_is_an_id() {
    let id = "ab".repeat(20);
    assert!(Commit::resolve_args(&id)[3].starts_with("abab"));
    assert_eq!(Commit::resolve_args("abab")[3], "refs/heads/abab^{commit}");
}

#[test]
fn git_counts_behind_first() {
    assert_eq!(Commit::parse_counts("2\t7\n"), (7, 2));
    assert_eq!(Commit::parse_counts(""), (0, 0));
}

#[test]
fn a_commit_names_its_parents_and_ends_its_message() {
    assert_eq!(
        Commit::write_args("t", &["a", "b"]),
        ["commit-tree", "t", "-p", "a", "-p", "b"]
    );
    assert_eq!(Commit::message("Water\n\n"), "Water\n");
}

#[test]
fn a_parent_is_asked_for_by_a_whole_id_alone() {
    let id = "ab".repeat(20);
    let args = Commit::parent_args(&id).unwrap();
    assert_eq!(args[3], format!("{id}^1^{{commit}}"));
    assert_eq!(Commit::parent_args("main"), None);
    assert_eq!(Commit::parent_args("--all"), None);
}
