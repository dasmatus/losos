use super::*;

#[test]
fn an_event_made_here_is_an_object_a_phone_reads() {
    let (_d, cloud) = cloud();
    let s = &cloud.store;
    let saved = save(
        s,
        "eva",
        None,
        &Save {
            calendar: String::new(),
            fields: fields("Dentist", "2026-10-23T09:00", "2026-10-23T10:00"),
        },
        None,
    )
    .unwrap();
    assert_eq!(saved.calendar, "personal");
    assert_eq!(saved.start, "2026-10-23T09:00:00");
    assert_eq!(saved.zone.as_deref(), Some("Europe/Bratislava"));
    let c = pim::collection(s, "eva", Kind::Calendar, "personal").unwrap();
    let objects = pim::objects(s, &c).unwrap();
    assert_eq!(objects.len(), 1);
    assert!(objects[0].data().contains("SUMMARY:Dentist\r\n"));
    // Listed in its week, and nobody else's.
    let week = occurrences(s, "eva", "2026-10-19", "2026-10-26").unwrap();
    assert_eq!(week.len(), 1);
    assert!(occurrences(s, "matus", "2026-10-19", "2026-10-26")
        .unwrap()
        .is_empty());
    assert!(matches!(
        get(s, "matus", &saved.id),
        Err(CalendarError::NotFound)
    ));
    // An edit with an old ETag is refused; with the right one it lands.
    let mut again = Save {
        calendar: "personal".into(),
        fields: fields("Dentist, Dr. Malá", "2026-10-23T09:30", "2026-10-23T10:00"),
    };
    assert!(matches!(
        save(s, "eva", Some(&saved.id), &again, Some("\"old\"")),
        Err(CalendarError::Changed)
    ));
    let edited = save(s, "eva", Some(&saved.id), &again, Some(&saved.etag)).unwrap();
    assert_eq!(edited.summary, "Dentist, Dr. Malá");
    assert_eq!(edited.id, saved.id);
    // Moved to another calendar.
    let work = create(
        s,
        "eva",
        &CalendarFields {
            name: Some("Work".into()),
            color: Some("#2266AA".into()),
            refresh: None,
        },
    )
    .unwrap();
    assert_eq!(work.color.as_deref(), Some("#2266aa"));
    again.calendar = work.uri.clone();
    let moved = save(s, "eva", Some(&edited.id), &again, None).unwrap();
    assert_eq!(moved.calendar, work.uri);
    assert_eq!(
        occurrences(s, "eva", "2026-10-19", "2026-10-26")
            .unwrap()
            .len(),
        1
    );
    delete(s, "eva", &moved.id, None).unwrap();
    assert!(occurrences(s, "eva", "2026-10-19", "2026-10-26")
        .unwrap()
        .is_empty());
}

#[test]
fn a_feed_fills_a_calendar_nobody_writes_to() {
    let (_d, cloud) = cloud();
    let s = &cloud.store;
    let c = make(s, "matus", "webcal", "Tax", None).unwrap();
    s.with_db(|db| {
        db.execute(
            "INSERT INTO calendar_feed (collection, url, refresh) VALUES (?1, 'webcal://f/t.ics', 86400)",
            params![c.id()],
        )?;
        Ok(())
    })
    .unwrap();
    let r = apply_feed(s, &c, tax_feed().as_bytes()).unwrap();
    assert_eq!((r.added, r.updated, r.removed), (2, 0, 0));
    // The same feed again changes nothing; one event fewer removes it.
    assert_eq!(
        apply_feed(s, &c, tax_feed().as_bytes()).unwrap(),
        Report::default()
    );
    let shorter = tax_feed().replace("BEGIN:VEVENT\r\nUID:vat@tax\r\nDTSTART;VALUE=DATE:20261025\r\nRRULE:FREQ=MONTHLY;BYMONTHDAY=25\r\nSUMMARY:VAT return\r\nEND:VEVENT\r\n", "");
    assert_eq!(apply_feed(s, &c, shorter.as_bytes()).unwrap().removed, 1);
    assert!(apply_feed(s, &c, b"<html>not found</html>").is_err());
    assert_eq!(pim::count(s, &c).unwrap(), 1);
    // The page may not write into it.
    assert!(read_only(s, c.id()));
    let attempt = Save {
        calendar: c.uri().clone(),
        fields: fields("Mine", "2026-10-23T09:00", "2026-10-23T10:00"),
    };
    assert!(matches!(
        save(s, "matus", None, &attempt, None),
        Err(CalendarError::ReadOnly)
    ));
    let listed = list(s, "matus").unwrap();
    let sub = listed.iter().find(|v| v.uri == *c.uri()).unwrap();
    assert!(sub.read_only);
    assert_eq!(sub.feed.as_ref().unwrap().url, "webcal://f/t.ics");
    assert!(publish(s, "matus", c.uri(), true).is_err());
    let year = occurrences(s, "matus", "2027-01-01", "2028-01-01").unwrap();
    assert_eq!(
        year.iter().map(|e| e.summary.as_str()).collect::<Vec<_>>(),
        vec!["Income tax return"]
    );
    assert!(year[0].read_only && year[0].all_day && year[0].repeats);
    assert_eq!(year[0].occurrence.as_deref(), Some("2027-03-31"));
}
