//! What the calendar's tests share: events, fields and a feed.

use super::civil::Civil;
use super::text::Text;
use super::*;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

mod feeds_invites;
mod reading;
mod repeats;
mod times;
mod writing;

fn day(y: i64, m: i64, d: i64) -> i64 {
    Civil::new(y, m, d).days() * 86_400
}
fn at(y: i64, m: i64, d: i64, h: i64, mi: i64) -> i64 {
    day(y, m, d) + h * 3600 + mi * 60
}
fn local(t: i64) -> String {
    Time::new(t, Zone::Floating).local()
}
fn one(text: &str) -> Event {
    let cal = Calendar::read(text);
    assert_eq!(cal.events().len(), 1, "{text}");
    cal.events().first().cloned().unwrap()
}
fn vevent(lines: &[&str]) -> String {
    let mut v = vec!["BEGIN:VCALENDAR", "VERSION:2.0", "BEGIN:VEVENT"];
    v.extend_from_slice(lines);
    v.extend_from_slice(&["END:VEVENT", "END:VCALENDAR", ""]);
    v.join("\r\n")
}

fn fields() -> Fields {
    Fields::default()
        .with_summary("Budget review".into())
        .with_location("Kitchen, upstairs".into())
        .with_start("2026-10-23T10:00".into())
        .with_end("2026-10-23T11:00".into())
        .with_zone(Some("Europe/Bratislava".into()))
        .with_organizer(Some(
            Person::default()
                .with_email("matus@mattbox.local".into())
                .with_name("Matus".into()),
        ))
        .with_attendees(vec![Person::default()
            .with_email("Eva@mattbox.local".into())
            .with_name("Eva".into())
            .with_matrix("@eva:mattbox.local".into())])
        .with_alarms(vec![15, 15, 60])
        .with_call("video".into())
}

/// A subscribed feed: two zones, a repeat with a moved instance, and an
/// event with no UID.
fn feed() -> String {
    [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Feed//EN",
        "METHOD:PUBLISH",
        "X-WR-CALNAME:Tax deadlines",
        "X-PUBLISHED-TTL:PT12H",
        "BEGIN:VTIMEZONE",
        "TZID:Europe/Bratislava",
        "BEGIN:STANDARD",
        "DTSTART:19701025T030000",
        "TZOFFSETFROM:+0200",
        "TZOFFSETTO:+0100",
        "END:STANDARD",
        "END:VTIMEZONE",
        "BEGIN:VTIMEZONE",
        "TZID:Europe/London",
        "END:VTIMEZONE",
        "BEGIN:VEVENT",
        "UID:a@feed",
        "DTSTART;VALUE=DATE:20270331",
        "SUMMARY:Income tax return",
        "END:VEVENT",
        "BEGIN:VEVENT",
        "UID:b@feed",
        "DTSTART;TZID=Europe/Bratislava:20261025T090000",
        "RRULE:FREQ=MONTHLY",
        "SUMMARY:VAT",
        "END:VEVENT",
        "BEGIN:VEVENT",
        "UID:b@feed",
        "RECURRENCE-ID;TZID=Europe/Bratislava:20261125T090000",
        "DTSTART;TZID=Europe/Bratislava:20261126T090000",
        "SUMMARY:VAT (moved)",
        "END:VEVENT",
        "BEGIN:VEVENT",
        "DTSTART:20261101T100000Z",
        "SUMMARY:No UID",
        "END:VEVENT",
        "END:VCALENDAR",
        "",
    ]
    .join("\r\n")
}
