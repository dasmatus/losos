//! Files of many events, and invitations.

use super::*;

#[test]
fn a_feed_splits_into_objects_with_their_zones() {
    let cal = Calendar::read(&feed());
    assert_eq!(cal.name, "Tax deadlines");
    assert_eq!(cal.refresh, Some(12 * 3600));
    assert_eq!(cal.method, "PUBLISH");
    let pieces = Piece::split(&feed(), 100);
    assert_eq!(pieces.len(), 3);
    assert_eq!(pieces[0].uid, "a@feed");
    assert!(!pieces[0].text.contains("VTIMEZONE"));
    assert!(pieces[1].text.contains("TZID:Europe/Bratislava"));
    assert!(!pieces[1].text.contains("Europe/London"));
    assert_eq!(pieces[1].text.matches("BEGIN:VEVENT").count(), 2);
    assert!(!pieces.iter().any(|p| p.text.contains("METHOD")));
    // The made-up UID is the same every time.
    assert!(pieces[2].uid.ends_with("@losos"));
    assert_eq!(Piece::split(&feed(), 100)[2], pieces[2]);
    assert!(pieces[2].text.contains(&format!("UID:{}", pieces[2].uid)));
    assert_eq!(Piece::split(&feed(), 2).len(), 2);
    assert_eq!(Piece::split("not a calendar", 10), [] as [Piece; 0]);
    // And back as one feed, each zone once, no reminders.
    let all = Calendar::bundle(
        "Mine",
        "#0a7d5a",
        &pieces.iter().map(|p| p.text.clone()).collect::<Vec<_>>(),
    );
    let again = Calendar::read(&all);
    assert_eq!(again.events.len(), 4);
    assert_eq!(again.name, "Mine");
    assert_eq!(all.matches("TZID:Europe/Bratislava").count(), 1);
}

#[test]
fn an_invitation_is_answered_and_the_answer_recorded() {
    let mine = fields().create("inv-1", 0).unwrap();
    let req = Invitation::request(&mine);
    assert!(req.contains("METHOD:REQUEST\r\n"));
    assert!(!req.contains("VALARM"));
    let cal = Calendar::read(&req);
    assert_eq!(cal.method, "REQUEST");
    // Eva says yes: her copy, and the reply to Matus.
    let hers = Invitation::answered(&req, "EVA@mattbox.local", "ACCEPTED").unwrap();
    assert!(!hers.contains("METHOD"));
    assert_eq!(one(&hers).attendees[0].status, "ACCEPTED");
    assert!(Invitation::answered(&req, "nobody@mattbox.local", "ACCEPTED").is_none());
    let answer = Invitation::reply(&req, "eva@mattbox.local", "ACCEPTED", 0).unwrap();
    let r = Calendar::read(&answer);
    assert_eq!(r.method, "REPLY");
    assert_eq!(r.events[0].uid, "inv-1");
    assert_eq!(r.events[0].attendees.len(), 1);
    assert!(!answer.contains("RSVP"));
    assert!(Invitation::reply(&req, "nobody@mattbox.local", "ACCEPTED", 0).is_none());
    // Matus records it on his own copy.
    let updated = Invitation::answered(&mine, "eva@mattbox.local", "ACCEPTED").unwrap();
    assert_eq!(one(&updated).attendees[0].status, "ACCEPTED");
    assert!(updated.contains("BEGIN:VALARM"));
}
