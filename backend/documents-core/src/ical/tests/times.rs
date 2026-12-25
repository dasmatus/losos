//! Dates, times and zones.

use super::*;

#[test]
fn civil_days_round_trip_and_weekdays() {
    for d in [-1000, 0, 365, 19_000, 20_745, 60_000] {
        assert_eq!(Civil::of_days(d).days(), d);
    }
    // 2026-10-22 is a Thursday.
    assert_eq!(Civil::weekday(Civil::new(2026, 10, 22).days()), 3);
    assert_eq!(Civil::weekday(Civil::new(2024, 2, 29).days()), 3);
}

#[test]
fn times_keep_how_they_were_meant() {
    let p = vec![("TZID".to_owned(), "Europe/Bratislava".to_owned())];
    let t = Time::read("20261022T080000", &p).unwrap();
    assert_eq!(*t.zone(), Zone::Tz("Europe/Bratislava".into()));
    assert_eq!(t.local(), "2026-10-22T08:00:00");
    assert_eq!(
        *Time::read("20261022T060000Z", &p).unwrap().zone(),
        Zone::Utc
    );
    let d = Time::read("20260331", &[]).unwrap();
    assert!(d.is_date());
    assert_eq!(d.local(), "2026-03-31");
    assert_eq!(Time::read("20260231", &[]), None);
    // Outlook's names and Mozilla's paths become IANA names.
    let outlook = vec![("TZID".to_owned(), "Central Europe Standard Time".to_owned())];
    assert_eq!(
        *Time::read("20261022T080000", &outlook).unwrap().zone(),
        Zone::Tz("Europe/Budapest".into())
    );
    let moz = vec![(
        "TZID".to_owned(),
        "/mozilla.org/20050126_1/Europe/Vienna".to_owned(),
    )];
    assert_eq!(
        *Time::read("20261022T080000", &moz).unwrap().zone(),
        Zone::Tz("Europe/Vienna".into())
    );
    assert_eq!(
        Time::from_page("2026-10-22T08:30", Some("Europe/Bratislava"))
            .unwrap()
            .property("DTSTART"),
        "DTSTART;TZID=Europe/Bratislava:20261022T083000"
    );
    assert_eq!(Time::from_page("2026-02-30", None), None);
    assert_eq!(Time::from_page("2026-10-22T08:30", Some("a;b")), None);
}
