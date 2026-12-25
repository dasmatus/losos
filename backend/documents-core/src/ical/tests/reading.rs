//! Lines and events read.

use super::*;

#[test]
fn lines_with_quoted_parameters_and_escapes_read_right() {
    let l = Line::parse("ATTENDEE;CN=\"Nováková, Eva\";PARTSTAT=ACCEPTED:mailto:eva@mattbox.local");
    assert_eq!(*l.name(), "ATTENDEE");
    assert_eq!(l.param("CN"), Some("Nováková, Eva"));
    assert_eq!(*l.value(), "mailto:eva@mattbox.local");
    assert_eq!(
        l.text(),
        "ATTENDEE;CN=\"Nováková, Eva\";PARTSTAT=ACCEPTED:mailto:eva@mattbox.local"
    );
    assert_eq!(Text::unescape("a\\, b\\; c\\nd\\\\"), "a, b; c\nd\\");
    assert_eq!(Text::escape("a, b; c\nd\\"), "a\\, b\\; c\\nd\\\\");
    let long = format!("SUMMARY:{}", "č".repeat(60));
    let folded = Line::fold(&long);
    assert!(folded.split("\r\n").all(|l| l.len() <= 75));
    assert_eq!(Line::unfold(&folded), vec![long]);
}

#[test]
fn an_event_reads_with_its_people_reminders_and_call() {
    let e = one(&vevent(&[
        "UID:e1",
        "DTSTART;TZID=Europe/Bratislava:20261022T100000",
        "DTEND;TZID=Europe/Bratislava:20261022T113000",
        "SUMMARY:Budget review\\, Q4",
        "LOCATION:Kitchen",
        "ORGANIZER;CN=Matus:mailto:matus@mattbox.local",
        "ATTENDEE;CN=Eva;PARTSTAT=TENTATIVE:mailto:Eva@mattbox.local",
        "X-LOSOS-CALL:video",
        "BEGIN:VALARM",
        "ACTION:DISPLAY",
        "TRIGGER:-PT15M",
        "END:VALARM",
        "BEGIN:VALARM",
        "TRIGGER;RELATED=START:-P1D",
        "END:VALARM",
    ]));
    assert_eq!(*e.summary(), "Budget review, Q4");
    assert_eq!(e.length(), 5400);
    assert_eq!(*e.organizer().as_ref().unwrap().name(), "Matus");
    assert_eq!(*e.attendees()[0].email(), "eva@mattbox.local");
    assert_eq!(*e.attendees()[0].status(), "TENTATIVE");
    assert_eq!(*e.alarms(), vec![900, 86_400]);
    assert_eq!(*e.call(), "video");
    // A day with no end lasts the day.
    let d = one(&vevent(&[
        "UID:d",
        "DTSTART;VALUE=DATE:20260331",
        "SUMMARY:Tax",
    ]));
    assert_eq!(d.length(), 86_400);
    assert!(d.start().is_date());
}
