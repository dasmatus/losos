use super::*;

#[test]
fn members_keep_what_they_could_do() {
    assert_eq!(Board::role(true, true), Permission::Admin);
    assert_eq!(Board::role(false, true), Permission::Admin);
    assert_eq!(Board::role(true, false), Permission::Write);
    assert_eq!(Board::role(false, false), Permission::Read);
}
