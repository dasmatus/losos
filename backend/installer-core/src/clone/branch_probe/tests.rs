use super::BranchProbe;

#[test]
fn it_asks_for_the_one_branch() {
    let probe = BranchProbe::new("https://git.test/x", "channel/daily");
    assert_eq!(
        probe.args(),
        [
            "ls-remote",
            "--exit-code",
            "--heads",
            "https://git.test/x",
            "refs/heads/channel/daily"
        ]
    );
    assert_eq!(
        probe.note(),
        "losos-install: https://git.test/x has no branch channel/daily; cloning its default branch"
    );
}

#[test]
fn only_an_answer_without_the_branch_counts_as_missing() {
    assert!(BranchProbe::missing(Some(2)));
    // Found, unreachable, killed by a signal.
    for code in [Some(0), Some(128), None] {
        assert!(!BranchProbe::missing(code), "{code:?}");
    }
}
