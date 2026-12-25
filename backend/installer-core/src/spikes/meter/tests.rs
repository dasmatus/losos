use super::Meter;

#[test]
fn memory_in_use_is_what_is_not_available() {
    assert_eq!(Meter::memory(4_000_000, 400_000), Some(90));
    assert_eq!(Meter::memory(100, 200), Some(0));
    assert_eq!(Meter::memory(0, 0), None);
}

#[test]
fn the_processor_is_measured_between_two_readings() {
    assert_eq!(Meter::processor(Some((100, 1000)), Some((175, 1100))), 75);
    assert_eq!(Meter::processor(Some((100, 1000)), Some((100, 1000))), 0);
    assert_eq!(Meter::processor(None, Some((175, 1100))), 0);
    assert_eq!(Meter::processor(Some((100, 1000)), None), 0);
}
