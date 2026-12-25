use super::*;

#[test]
fn a_writer_does_not_run_the_repository() {
    assert!(Managing::Delete.by(Permission::Admin).is_ok());
    let refused = Managing::Change.by(Permission::Write).unwrap_err();
    assert_eq!(refused.status(), 403);
    assert_eq!(
        *refused.message(),
        "Only the repository's administrators may change it."
    );
}
