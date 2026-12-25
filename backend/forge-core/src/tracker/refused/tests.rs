use super::Refused;
use alloc::string::ToString;

#[test]
fn a_change_the_person_can_mend_is_told_to_them() {
    for asked in [Refused::Due, Refused::State, Refused::Cycle] {
        assert!(Refused::is_asked(&asked.to_string()));
    }
    assert!(Refused::is_asked(&Refused::UnderItself.to_string()));
    assert!(!Refused::is_asked("database is locked"));
}
