use super::*;

#[test]
fn a_day_reads_in_each_language() {
    let day = LongDate::of_seconds(1_798_012_800);
    assert_eq!(day.text(Locale::En), "23 December 2026");
    assert_eq!(day.text(Locale::Sk), "23. decembra 2026");
    let leap = LongDate::of_seconds(1_835_395_200);
    assert_eq!(leap.text(Locale::De), "29. Februar 2028");
    let iso = LongDate::of_iso("2027-03-01T00:00:00Z").expect("a day");
    assert_eq!(iso.text(Locale::De), "1. März 2027");
    assert!(LongDate::of_iso("soon").is_none());
}
