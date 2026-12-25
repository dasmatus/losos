use super::{Budget, Entry, ImportError, ImportLimits};

#[test]
fn an_entry_over_its_cap_is_named_for_what_it_is() {
    let over = ImportLimits::media() + 1;
    assert_eq!(
        Entry::Part.admit("a.xml", over),
        Err(ImportError::PartTooLarge("a.xml".into()))
    );
    assert_eq!(
        Entry::Picture.admit("a.png", over),
        Err(ImportError::MediaTooLarge("a.png".into()))
    );
    assert_eq!(Entry::Picture.admit("a.png", over - 1), Ok(()));
}

#[test]
fn an_entry_may_expand_a_hundred_times_past_the_floor() {
    let len = ImportLimits::ratio_floor() + 100;
    let packed = len.div_ceil(100);
    let mut budget = Budget::default();
    assert_eq!(budget.charge(Entry::Part, "a.xml", len, packed), Ok(()));
    assert_eq!(
        budget.charge(Entry::Part, "a.xml", len, packed - 1),
        Err(ImportError::SuspiciousRatio("a.xml".into()))
    );
    let floor = ImportLimits::ratio_floor();
    assert_eq!(budget.charge(Entry::Part, "a.xml", floor, 0), Ok(()));
}

#[test]
fn pictures_have_a_total_of_their_own() {
    let mut budget = Budget::default();
    let one = ImportLimits::media();
    for _ in 0..2 {
        assert_eq!(budget.charge(Entry::Picture, "a.png", one, one), Ok(()));
    }
    assert_eq!(
        budget.charge(Entry::Picture, "a.png", 1, 1),
        Err(ImportError::MediaTotalTooLarge)
    );
}
