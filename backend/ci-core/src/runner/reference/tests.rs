use super::{Inside, Reference, String};

#[test]
fn a_uses_names_a_repository_or_a_folder() {
    let remote = |uses: &str| match Reference::parse(uses) {
        Ok(Reference::Remote {
            repo,
            git_ref,
            path,
        }) => Some((repo, git_ref, path)),
        _ => None,
    };
    assert_eq!(
        remote("actions/setup-node@v4"),
        Some(("actions/setup-node".into(), "v4".into(), String::new()))
    );
    assert_eq!(
        remote("github/codeql-action/init@v3"),
        Some(("github/codeql-action".into(), "v3".into(), "init".into()))
    );
    for bad in [
        "../x@v1",
        "a/b",
        "a/b@",
        "a/b@../c",
        "a/b/../c@v1",
        "a b/c@v1",
        "a/b@/etc",
        "a/b//etc@v1",
    ] {
        assert!(Reference::parse(bad).is_err(), "{bad}");
    }
    assert_eq!(
        Reference::parse("./a/../../b").unwrap_err(),
        "A local action stays inside the workspace."
    );
}

#[test]
fn an_action_has_a_folder_inside() {
    let at = |uses: &str| Reference::parse(uses).unwrap().inside(&Inside::container());
    assert_eq!(at("./.github/greet/"), "/github/workspace/.github/greet");
    assert_eq!(at(".//etc"), "/github/workspace/etc");
    assert_eq!(at("a/b@v1"), "/github/actions/a/b/v1");
    assert_eq!(at("a/b/c@v1"), "/github/actions/a/b/v1/c");
}
