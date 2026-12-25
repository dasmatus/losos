use super::*;

#[test]
fn an_import_twice_updates_and_a_published_calendar_serves_it() {
    let (_d, cloud) = cloud();
    let s = &cloud.store;
    let (cal, r) = import(s, "matus", None, None, tax_feed().as_bytes()).unwrap();
    assert_eq!((r.added, r.updated), (2, 0));
    assert!(cal.uri.starts_with("calendar-") && cal.name == "Tax deadlines");
    let (_, r) = import(s, "matus", Some(&cal.uri), None, tax_feed().as_bytes()).unwrap();
    assert_eq!((r.added, r.updated), (0, 2));
    let (named, _) = import(s, "matus", None, Some("Taxes"), tax_feed().as_bytes()).unwrap();
    assert_eq!(named.name, "Taxes");
    let before = calendars(s, "matus").unwrap().len();
    assert!(import(s, "matus", None, None, b"BEGIN:VCARD\r\nEND:VCARD\r\n").is_err());
    assert_eq!(calendars(s, "matus").unwrap().len(), before);
    let (_, r) = import(s, "matus", Some("personal"), None, tax_feed().as_bytes()).unwrap();
    assert_eq!(r.added, 2);
    let published = publish(s, "matus", "personal", true)
        .unwrap()
        .published
        .unwrap();
    let token = published
        .trim_start_matches("/cloud/feed/")
        .trim_end_matches(".ics");
    let text = feed(s, token).unwrap();
    let back = ical::Calendar::read(&text);
    assert_eq!(back.events().len(), 2);
    assert_eq!(*back.name(), "Personal");
    assert!(
        Routes::public(&cloud, "GET", &format!("/cloud/feed/{token}.ics"))
            .unwrap()
            .status()
            .is_success()
    );
    assert_eq!(
        Routes::public(&cloud, "GET", "/cloud/feed/nothing-of-the-sort-here.ics")
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    // Taken back: the address stops working.
    publish(s, "matus", "personal", false).unwrap();
    assert!(feed(s, token).is_err());
}

#[test]
fn one_occurrence_of_a_repeat_goes() {
    let (_d, cloud) = cloud();
    let s = &cloud.store;
    let mut f = fields("Spanish", "2026-10-19T08:00", "2026-10-19T08:45");
    f.set_repeat(Some(
        Repeat::build()
            .freq(ical::Freq::Weekly)
            .interval(1)
            .until(None)
            .count(None)
            .days(vec!["MO".into(), "WE".into()])
            .offset(0)
            .done(),
    ));
    let e = save(
        s,
        "matus",
        None,
        &Save {
            calendar: String::new(),
            fields: f,
        },
        None,
    )
    .unwrap();
    // A window is read a day wider each way, for the page to place
    // events in other zones: Sunday 25th ends it short of the next Monday.
    let two = occurrences(s, "matus", "2026-10-19", "2026-10-25").unwrap();
    assert_eq!(two.len(), 2);
    assert_eq!(two[1].occurrence.as_deref(), Some("2026-10-21T08:00:00"));
    delete(s, "matus", &e.id, Some("2026-10-21T08:00:00")).unwrap();
    let one = occurrences(s, "matus", "2026-10-19", "2026-10-25").unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].start, "2026-10-19T08:00:00");
}

#[test]
fn an_invitation_goes_out_comes_back_answered_and_is_recorded() {
    let (_d, cloud) = cloud();
    let s = &cloud.store;
    let mut f = fields("Budget review", "2026-10-23T10:00", "2026-10-23T11:00");
    f.set_organizer(Some(
        Person::default()
            .with_email("matus@mattbox.local".into())
            .with_name("Matus".into()),
    ));
    f.set_attendees(vec![Person::default()
        .with_email("eva@mattbox.local".into())
        .with_name("Eva".into())]);
    let e = save(
        s,
        "matus",
        None,
        &Save {
            calendar: String::new(),
            fields: f,
        },
        None,
    )
    .unwrap();
    let req = invite(s, "matus", &e.id).unwrap();
    // Eva reads it: nothing stored yet, her answer is asked for.
    let seen = read_invitation(s, "eva", &req, "eva@mattbox.local").unwrap();
    assert_eq!(seen.method, "REQUEST");
    assert_eq!(seen.status, "NEEDS-ACTION");
    assert!(seen.stored.is_none());
    let done = answer(
        s,
        "eva",
        &AnswerBody {
            ics: req.clone(),
            email: "eva@mattbox.local".into(),
            status: "accepted".into(),
            calendar: String::new(),
        },
    )
    .unwrap();
    assert_eq!(done.to, "matus@mattbox.local");
    assert_eq!(done.subject, "Accepted: Budget review");
    let hers = occurrences(s, "eva", "2026-10-19", "2026-10-26").unwrap();
    assert_eq!(hers.len(), 1);
    assert_eq!(*hers[0].attendees[0].status(), "ACCEPTED");
    assert_eq!(
        read_invitation(s, "eva", &req, "eva@mattbox.local")
            .unwrap()
            .status,
        "ACCEPTED"
    );
    // Changing her mind updates the same copy.
    answer(
        s,
        "eva",
        &AnswerBody {
            ics: req.clone(),
            email: "eva@mattbox.local".into(),
            status: "DECLINED".into(),
            calendar: String::new(),
        },
    )
    .unwrap();
    assert_eq!(
        *occurrences(s, "eva", "2026-10-19", "2026-10-26").unwrap()[0].attendees[0].status(),
        "DECLINED"
    );
    // Someone not invited cannot answer.
    assert!(answer(
        s,
        "jana",
        &AnswerBody {
            ics: req.clone(),
            email: "jana@mattbox.local".into(),
            status: "ACCEPTED".into(),
            calendar: String::new()
        }
    )
    .is_err());
    // Matus records her reply.
    let recorded = apply(s, "matus", &done.reply).unwrap();
    assert_eq!(*recorded.attendees[0].status(), "ACCEPTED");
    // A cancellation from someone who is not the organizer is refused.
    let fake = req.replace("METHOD:REQUEST", "METHOD:CANCEL").replace(
        "ORGANIZER;CN=Matus:mailto:matus@mattbox.local",
        "ORGANIZER:mailto:x@y.z",
    );
    assert!(apply(s, "eva", &fake).is_err());
    let cancel = req.replace("METHOD:REQUEST", "METHOD:CANCEL");
    let gone = apply(s, "eva", &cancel).unwrap();
    assert_eq!(gone.status, "CANCELLED");
    assert!(occurrences(s, "eva", "2026-10-19", "2026-10-26")
        .unwrap()
        .is_empty());
}
