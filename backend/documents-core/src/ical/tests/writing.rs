//! Events the page writes, edits and leaves out.

use super::*;

#[test]
fn an_event_the_page_writes_reads_back_the_same() {
    let text = fields()
        .create("uid-1@losos", at(2026, 10, 22, 7, 0))
        .unwrap();
    assert!(
        text.contains("DTSTART;TZID=Europe/Bratislava:20261023T100000\r\n"),
        "{text}"
    );
    assert!(text.contains("LOCATION:Kitchen\\, upstairs\r\n"), "{text}");
    assert!(text.contains("TRIGGER:-PT15M\r\n") && text.contains("TRIGGER:-PT60M\r\n"));
    assert_eq!(text.matches("BEGIN:VALARM").count(), 2);
    let e = one(&text);
    assert_eq!(*e.summary(), "Budget review");
    assert_eq!(*e.location(), "Kitchen, upstairs");
    assert_eq!(e.length(), 3600);
    assert_eq!(*e.alarms(), vec![900, 3600]);
    assert_eq!(e.attendees().len(), 1);
    assert_eq!(*e.attendees()[0].email(), "eva@mattbox.local");
    assert_eq!(*e.attendees()[0].status(), "NEEDS-ACTION");
    assert_eq!(*e.attendees()[0].matrix(), "@eva:mattbox.local");
    assert_eq!(*e.call(), "video");
    // Refused: no title, an end before the start, a bad address.
    let mut bad = fields();
    bad.set_summary(" ".into());
    assert!(bad.create("u", 0).is_err());
    let mut bad = fields();
    bad.set_end("2026-10-23T09:00".into());
    assert!(bad.create("u", 0).is_err());
    let mut bad = fields();
    bad.attendees_mut()[0].set_email("eva@x\r\nATTENDEE:mailto:x@y".into());
    assert!(bad.create("u", 0).is_err());
}

#[test]
fn an_edit_keeps_what_a_phone_wrote_and_who_answered() {
    let phone = vevent(&[
        "UID:p1",
        "DTSTAMP:20261001T000000Z",
        "DTSTART;TZID=Europe/Bratislava:20261023T100000",
        "DTEND;TZID=Europe/Bratislava:20261023T110000",
        "SUMMARY:Old title",
        "ORGANIZER:mailto:matus@mattbox.local",
        "ATTENDEE;PARTSTAT=ACCEPTED:mailto:eva@mattbox.local",
        "X-APPLE-TRAVEL-ADVISORY-BEHAVIOR:AUTOMATIC",
        "CATEGORIES:Work",
        "SEQUENCE:2",
        "BEGIN:VALARM",
        "TRIGGER:-PT5M",
        "END:VALARM",
    ]);
    let out = fields().rewrite(&phone, at(2026, 10, 22, 7, 0)).unwrap();
    let e = one(&out);
    assert_eq!(*e.summary(), "Budget review");
    assert_eq!(*e.uid(), "p1");
    assert_eq!(e.sequence(), 3);
    assert_eq!(*e.attendees()[0].status(), "ACCEPTED");
    assert_eq!(*e.alarms(), vec![900, 3600]);
    assert!(out.contains("X-APPLE-TRAVEL-ADVISORY-BEHAVIOR:AUTOMATIC\r\n"));
    assert!(out.contains("CATEGORIES:Work\r\n"));
    assert!(!out.contains("Old title") && !out.contains("-PT5M"));
    assert_eq!(out.matches("BEGIN:VEVENT").count(), 1);
}

#[test]
fn a_repeat_the_page_cannot_show_stays_when_asked() {
    let phone = vevent(&[
        "UID:p2",
        "DTSTART;TZID=Europe/Bratislava:20261023T100000",
        "DTEND;TZID=Europe/Bratislava:20261023T110000",
        "SUMMARY:Choir",
        "RRULE:FREQ=MONTHLY;BYDAY=2TU,4TU",
        "EXDATE;TZID=Europe/Bratislava:20261110T100000",
    ]);
    let mut f = fields();
    f.attendees_mut().clear();
    f.set_keep_repeat(true);
    let out = f.rewrite(&phone, 0).unwrap();
    assert!(
        out.contains("RRULE:FREQ=MONTHLY;BYDAY=2TU,4TU\r\n"),
        "{out}"
    );
    assert!(out.contains("EXDATE;TZID=Europe/Bratislava:20261110T100000\r\n"));
    f.set_keep_repeat(false);
    let out = f.rewrite(&phone, 0).unwrap();
    assert!(!out.contains("RRULE") && !out.contains("EXDATE"));
}

#[test]
fn a_repeat_from_the_page_and_one_occurrence_left_out() {
    let mut f = fields();
    f.attendees_mut().clear();
    f.set_repeat(Some(
        Repeat::build()
            .freq(Freq::Weekly)
            .interval(1)
            .until(Some("2026-11-30".into()))
            .count(None)
            .days(vec!["FR".into(), "MO".into()])
            .offset(60)
            .done(),
    ));
    let text = f.create("r1", 0).unwrap();
    assert!(
        text.contains("RRULE:FREQ=WEEKLY;UNTIL=20261130T225959Z;BYDAY=FR,MO\r\n"),
        "{text}"
    );
    let e = one(&text);
    assert_eq!(
        *Repeat::of(e.rule().as_ref().unwrap()).unwrap().days(),
        vec!["FR", "MO"]
    );
    let all = e.starts(day(2026, 11, 23), day(2026, 12, 8), &[], 10);
    assert_eq!(
        all.iter().map(|t| local(*t)).collect::<Vec<_>>(),
        vec![
            "2026-11-23T10:00:00",
            "2026-11-27T10:00:00",
            "2026-11-30T10:00:00"
        ]
    );
    let out = Time::new(
        at(2026, 11, 27, 10, 0),
        Zone::Tz("Europe/Bratislava".into()),
    )
    .exclude_from(&text)
    .unwrap();
    let e = one(&out);
    assert_eq!(
        e.starts(day(2026, 11, 23), day(2026, 12, 8), &[], 10).len(),
        2
    );
    // The EXDATE stays through an edit that keeps the start.
    let again = f.rewrite(&out, 0).unwrap();
    assert!(
        again.contains("EXDATE;TZID=Europe/Bratislava:20261127T100000\r\n"),
        "{again}"
    );
}
