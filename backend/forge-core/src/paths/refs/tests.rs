use super::*;

#[test]
fn a_ref_is_the_default_branch_a_branch_or_named_in_full() {
    assert_eq!(RefName::wanted(" ", "main"), "refs/heads/main");
    assert_eq!(RefName::wanted("fix/a", "main"), "refs/heads/fix/a");
    assert_eq!(RefName::wanted("refs/tags/v1", "main"), "refs/tags/v1");
    assert!(RefName::is_plain("refs/heads/fix-1.2_b"));
    assert!(!RefName::is_plain("refs/heads/a..b"));
    assert!(!RefName::is_plain("refs/heads/a^{commit}"));
    assert!(!RefName::is_plain("refs/heads/a b"));
}

#[test]
fn a_page_asks_for_a_branch_or_a_commit() {
    assert!(RefName::is_askable("main"));
    assert!(RefName::is_askable(&"a".repeat(40)));
    assert!(!RefName::is_askable("--output=x"));
    assert!(!RefName::is_askable("main~1"));
}

#[test]
fn a_first_push_makes_its_branch_the_default() {
    let refs = ["refs/tags/v1", "refs/heads/trunk", "refs/heads/zoo"];
    assert_eq!(
        RefName::new_default(&refs, "main").as_deref(),
        Some("trunk")
    );
    assert_eq!(RefName::new_default(&refs, "zoo"), None);
    assert_eq!(RefName::new_default(&refs[..1], "main"), None);
}
