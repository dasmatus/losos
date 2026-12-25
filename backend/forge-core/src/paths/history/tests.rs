use super::*;

#[test]
fn a_page_of_history_is_one_to_a_hundred_commits() {
    assert_eq!(CommitRow::page(None), 30);
    assert_eq!(CommitRow::page(Some(0)), 1);
    assert_eq!(CommitRow::page(Some(5000)), 100);
}

#[test]
fn the_default_branch_comes_first_then_by_name() {
    let commit = CommitRow {
        sha: "abc",
        author_name: "Eva",
        author_email: "eva@box",
        date: "2026-01-01",
        subject: "Fix",
        body: "",
    };
    assert_eq!(commit.json()["author"]["email"], "eva@box");
    let rows = [("Zoo", false), ("alpha", false), ("main", true)].map(|(name, default)| {
        let last = (name != "alpha").then_some(commit);
        BranchRow {
            name,
            default,
            sha: "abc",
            last,
        }
    });
    let listed = BranchRow::listed(rows.to_vec());
    let names: Vec<_> = listed.iter().map(|row| row["name"].clone()).collect();
    assert_eq!(names, ["main", "alpha", "Zoo"]);
    assert_eq!(listed[0]["commit"]["subject"], "Fix");
    assert_eq!(listed[1]["commit"]["author"], Value::Null);
}
