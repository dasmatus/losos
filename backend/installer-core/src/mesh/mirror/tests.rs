use super::Mirror;

#[test]
fn every_call_names_the_one_branch() {
    let mirror = Mirror::new("git://m", "mesh");
    assert_eq!(mirror.heads().join(" "), "ls-remote -q --heads git://m");
    assert_eq!(
        mirror.fetch_only().join(" "),
        "fetch -q --depth 1 --no-tags git://m refs/heads/mesh"
    );
    assert_eq!(
        mirror.fetch_parent().join(" "),
        "fetch -q --depth 1 git://m refs/heads/mesh"
    );
    assert_eq!(Mirror::fetched("a.nix"), "FETCH_HEAD:a.nix");
}

#[test]
fn a_push_is_never_forced() {
    assert_eq!(
        Mirror::new("git://m", "mesh").push("c0ffee").join(" "),
        "push -q git://m c0ffee:refs/heads/mesh"
    );
}

#[test]
fn a_commit_has_a_parent_only_when_the_branch_was_there() {
    assert_eq!(
        Mirror::commit("t1", true, ["Add", "Why"]).join(" "),
        "commit-tree t1 -p FETCH_HEAD -m Add -m Why"
    );
    assert_eq!(
        Mirror::commit("t1", false, ["Add", "Why"]).join(" "),
        "commit-tree t1 -m Add -m Why"
    );
}
