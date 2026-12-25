use super::*;

#[test]
fn a_token_does_no_more_than_its_scopes() {
    let held = |best, reads, writes| ProjectAccess::scoped(best, reads, writes);
    assert_eq!(held(Permission::Admin, true, true), Permission::Admin);
    assert_eq!(held(Permission::Admin, true, false), Permission::Read);
    assert_eq!(held(Permission::Read, true, false), Permission::Read);
    assert_eq!(held(Permission::Read, false, false), Permission::None);
}
