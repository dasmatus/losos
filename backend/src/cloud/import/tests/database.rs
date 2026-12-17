use super::*;

#[test]
fn a_nextcloud_database_dump_comes_across_and_a_second_run_adds_nothing() {
    let dump = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    let w = |name: &str, v: serde_json::Value| {
        fs::write(dump.path().join(format!("{name}.json")), v.to_string()).unwrap();
    };
    let event = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:e1\r\nDTSTART:20261023T090000Z\r\nSUMMARY:Dentist\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let task = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:t1\r\nSUMMARY:Milk\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let card = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:c1\r\nFN:Eva\r\nEND:VCARD\r\n";
    dump_pim(&w, event, task, card);
    dump_deck(&w);

    let cloud = Cloud::open(root.path(), Config::default()).unwrap();
    let r = database(&cloud, dump.path()).unwrap();
    let me = &r.people["notshared"];
    assert_eq!((me.calendars, me.events, me.tasks), (1, 1, 1));
    assert_eq!((me.boards, me.cards), (1, 2));
    assert_eq!(me.not_moved.len(), 3, "{:?}", me.not_moved);
    assert!(me.not_moved.iter().any(|l| l.contains("bad.ics")));
    assert!(me.not_moved.iter().any(|l| l.contains("family")));
    // A subscription is one again, read on the cloud's next pass; one
    // to an address it cannot read is named instead.
    assert!(me
        .not_moved
        .iter()
        .any(|l| l.contains("ftp://example.org/o.ics")));
    let subs: Vec<_> = crate::cloud::calendar::list(&cloud.store, "notshared")
        .unwrap()
        .into_iter()
        .filter(|c| c.read_only)
        .collect();
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].name, "Holidays");
    let feed = subs[0].feed.as_ref().unwrap();
    assert_eq!(
        (feed.url.as_str(), feed.refresh),
        ("webcal://example.org/h.ics", 7 * 86_400)
    );
    assert_eq!(
        cloud
            .store
            .read_bytes("notshared", "From Nextcloud/bad.ics")
            .unwrap(),
        b"not a calendar"
    );
    assert_eq!(r.people["eva"].contacts, 1);

    let cal = pim::collection(&cloud.store, "notshared", Kind::Calendar, "personal").unwrap();
    assert_eq!(
        pim::object(&cloud.store, &cal, "e1.ics").unwrap().data,
        event
    );
    assert!(pim::collection(
        &cloud.store,
        "notshared",
        Kind::Calendar,
        "contact_birthdays"
    )
    .is_err());

    let list = boards::list(&cloud.store, "eva").unwrap();
    assert_eq!(list.len(), 1, "shared with eva");
    let full = boards::get(&cloud.store, "notshared", list[0].id).unwrap();
    assert_eq!(full.columns[0].title, "To do");
    let c = &full.columns[0].cards[0];
    assert_eq!(c.labels, vec!["Wood".to_owned()]);
    assert_eq!(c.assignees, vec!["eva".to_owned()]);
    assert_eq!(c.comments[0].body, "I'll pick them up");
    assert_eq!(c.due, pim::parse_time("20261025T120000").map(|t| t.0));
    assert!(full.columns[1].cards[0].done_at.is_some());

    write_notes(&cloud, &r).unwrap();
    let note = String::from_utf8(
        cloud
            .store
            .read_bytes("notshared", "From Nextcloud/Not moved.txt")
            .unwrap(),
    )
    .unwrap();
    assert!(note.contains("ftp://example.org/o.ics"));

    // Again: nothing doubles.
    let again = database(&cloud, dump.path()).unwrap();
    assert_eq!(again.people["notshared"].boards, 0);
    assert_eq!(boards::list(&cloud.store, "notshared").unwrap().len(), 1);
    assert_eq!(pim::count(&cloud.store, &cal).unwrap(), 2);
    let subs = crate::cloud::calendar::list(&cloud.store, "notshared").unwrap();
    assert_eq!(subs.iter().filter(|c| c.read_only).count(), 1);
}

/// Calendars, their objects, address books and cards.
fn dump_pim(w: &dyn Fn(&str, serde_json::Value), event: &str, task: &str, card: &str) {
    w(
        "users",
        serde_json::json!([{"uid": "notshared"}, {"uid": "eva"}]),
    );
    w(
        "calendars",
        serde_json::json!([
            {"id": 1, "principaluri": "principals/users/notshared", "uri": "personal", "displayname": "Personal", "calendarcolor": "#0082c9", "components": "VEVENT,VTODO", "deleted_at": null},
            {"id": 2, "principaluri": "principals/users/notshared", "uri": "contact_birthdays", "displayname": "Birthdays", "components": "VEVENT"},
            {"id": 3, "principaluri": "principals/system/system", "uri": "x", "components": "VEVENT"}
        ]),
    );
    w(
        "calendarobjects",
        serde_json::json!([
            {"calendarid": 1, "uri": "e1.ics", "calendardata": hex(event), "calendartype": 0, "deleted_at": null},
            {"calendarid": 1, "uri": "t1.ics", "calendardata": hex(task), "calendartype": 0},
            {"calendarid": 1, "uri": "gone.ics", "calendardata": hex(event), "calendartype": 0, "deleted_at": 1_700_000_000},
            {"calendarid": 1, "uri": "bad.ics", "calendardata": hex("not a calendar"), "calendartype": 0}
        ]),
    );
    w(
        "addressbooks",
        serde_json::json!([{"id": 7, "principaluri": "principals/users/eva", "uri": "contacts", "displayname": "Contacts"}]),
    );
    w(
        "cards",
        serde_json::json!([{"addressbookid": 7, "uri": "c1.vcf", "carddata": hex(card)}]),
    );
}

/// Deck boards with their stacks, cards, labels and sharing, comments and
/// calendar subscriptions.
fn dump_deck(w: &dyn Fn(&str, serde_json::Value)) {
    w(
        "deck_boards",
        serde_json::json!([
            {"id": 10, "title": "Garden shed", "owner": "notshared", "color": "31CC7C", "archived": false, "deleted_at": 0, "last_modified": 1_760_000_000},
            {"id": 11, "title": "Deleted", "owner": "notshared", "deleted_at": 1_760_000_000}
        ]),
    );
    w(
        "deck_stacks",
        serde_json::json!([
            {"id": 21, "board_id": 10, "title": "Done", "order": 2, "deleted_at": 0},
            {"id": 20, "board_id": 10, "title": "To do", "order": 1, "deleted_at": 0}
        ]),
    );
    w(
        "deck_cards",
        serde_json::json!([
            {"id": 30, "stack_id": 20, "title": "Buy boards", "description": "48 larch", "order": 0, "duedate": "2026-10-25T12:00:00", "archived": false, "deleted_at": 0, "done": null},
            {"id": 31, "stack_id": 21, "title": "Pour the base", "order": 0, "deleted_at": 0, "done": "2026-10-01T08:00:00"}
        ]),
    );
    w(
        "deck_labels",
        serde_json::json!([{"id": 40, "board_id": 10, "title": "Wood", "color": "31CC7C"}]),
    );
    w(
        "deck_assigned_labels",
        serde_json::json!([{"label_id": 40, "card_id": 30}]),
    );
    w(
        "deck_assigned_users",
        serde_json::json!([{"card_id": 30, "participant": "eva", "type": 0}]),
    );
    w(
        "deck_board_acl",
        serde_json::json!([
            {"board_id": 10, "type": 0, "participant": "eva", "permission_edit": true, "permission_share": false, "permission_manage": false},
            {"board_id": 10, "type": 1, "participant": "family", "permission_edit": true}
        ]),
    );
    w(
        "comments",
        serde_json::json!([{"object_type": "deckCard", "object_id": "30", "actor_id": "eva", "message": "I'll pick them up", "verb": "comment", "creation_timestamp": "2026-10-20T10:00:00"}]),
    );
    w(
        "calendarsubscriptions",
        serde_json::json!([
            {"principaluri": "principals/users/notshared", "displayname": "Holidays", "source": "webcal://example.org/h.ics", "refreshrate": "P1W", "calendarcolor": "#0a7d5a"},
            {"principaluri": "principals/users/notshared", "displayname": "Old", "source": "ftp://example.org/o.ics"}
        ]),
    );
}
