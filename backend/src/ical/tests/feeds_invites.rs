use super::*;

#[test]
fn a_feed_splits_into_objects_with_their_zones() {
    let cal = parse(FEED);
    assert_eq!(cal.name, "Tax deadlines");
    assert_eq!(cal.refresh, Some(12 * 3600));
    assert_eq!(cal.method, "PUBLISH");
    let pieces = split(FEED, 100);
    assert_eq!(pieces.len(), 3);
    assert_eq!(pieces[0].uid, "a@feed");
    assert!(!pieces[0].text.contains("VTIMEZONE"));
    assert!(pieces[1].text.contains("TZID:Europe/Bratislava"));
    assert!(!pieces[1].text.contains("Europe/London"));
    assert_eq!(pieces[1].text.matches("BEGIN:VEVENT").count(), 2);
    assert!(!pieces.iter().any(|p| p.text.contains("METHOD")));
    // The made-up UID is the same every time.
    assert!(pieces[2].uid.ends_with("@losos"));
    assert_eq!(split(FEED, 100)[2], pieces[2]);
    assert!(pieces[2].text.contains(&format!("UID:{}", pieces[2].uid)));
    assert_eq!(split(FEED, 2).len(), 2);
    assert_eq!(split("not a calendar", 10), [] as [crate::ical::Piece; 0]);
    // And back as one feed, each zone once, no reminders.
    let all = bundle(
        "Mine",
        "#0a7d5a",
        &pieces.iter().map(|p| p.text.clone()).collect::<Vec<_>>(),
    );
    let again = parse(&all);
    assert_eq!(again.events.len(), 4);
    assert_eq!(again.name, "Mine");
    assert_eq!(all.matches("TZID:Europe/Bratislava").count(), 1);
}

#[test]
fn an_invitation_is_answered_and_the_answer_recorded() {
    let mine = create("inv-1", &fields(), 0).unwrap();
    let req = request(&mine);
    assert!(req.contains("METHOD:REQUEST\r\n"));
    assert!(!req.contains("VALARM"));
    let cal = parse(&req);
    assert_eq!(cal.method, "REQUEST");
    // Eva says yes: her copy, and the reply to Matus.
    let hers = with_partstat(&req, "EVA@mattbox.local", "ACCEPTED").unwrap();
    assert!(!hers.contains("METHOD"));
    assert_eq!(one(&hers).attendees[0].status, "ACCEPTED");
    assert!(with_partstat(&req, "nobody@mattbox.local", "ACCEPTED").is_none());
    let answer = reply(&req, "eva@mattbox.local", "ACCEPTED", 0).unwrap();
    let r = parse(&answer);
    assert_eq!(r.method, "REPLY");
    assert_eq!(r.events[0].uid, "inv-1");
    assert_eq!(r.events[0].attendees.len(), 1);
    assert!(!answer.contains("RSVP"));
    assert!(reply(&req, "nobody@mattbox.local", "ACCEPTED", 0).is_none());
    // Matus records it on his own copy.
    let updated = with_partstat(&mine, "eva@mattbox.local", "ACCEPTED").unwrap();
    assert_eq!(one(&updated).attendees[0].status, "ACCEPTED");
    assert!(updated.contains("BEGIN:VALARM"));
}
