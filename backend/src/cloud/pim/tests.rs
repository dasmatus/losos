use super::*;

fn event() -> &'static str {
    "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//test//EN\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Bratislava\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:abc-1\r\nDTSTART;TZID=Europe/Bratislava:20261023T090000\r\nDURATION:PT1H30M\r\nSUMMARY:Dentist\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    init(&store).unwrap();
    (dir, store)
}

#[test]
fn facts_come_out_of_an_event_a_task_and_a_card() {
    let f = facts(Kind::Calendar, event()).unwrap();
    assert_eq!(f.component.as_deref(), Some("VEVENT"));
    assert_eq!(f.uid.as_deref(), Some("abc-1"));
    let start = parse_time("20261023T090000").unwrap().0;
    assert_eq!(f.first, Some(start));
    assert_eq!(f.last, Some(start + 5400));

    let task =
        "BEGIN:VCALENDAR\nBEGIN:VTODO\nUID:t1\nSUMMARY:Buy\n  milk\nEND:VTODO\nEND:VCALENDAR\n";
    let f = facts(Kind::Calendar, task).unwrap();
    assert_eq!(f.component.as_deref(), Some("VTODO"));
    assert_eq!(f.first, None);
    assert!(unfold(task).contains(&"SUMMARY:Buy milk".to_owned()));

    let card = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:c1\r\nFN:Eva\r\nEND:VCARD\r\n";
    assert_eq!(
        facts(Kind::AddressBook, card).unwrap().uid.as_deref(),
        Some("c1")
    );
    assert!(facts(Kind::AddressBook, event()).is_none());
    assert!(facts(Kind::Calendar, "hello").is_none());
}

#[test]
fn dates_durations_and_repeats() {
    assert_eq!(parse_time("19700102"), Some((86_400, true)));
    assert_eq!(parse_time("20000301T000000Z").unwrap().0, 951_868_800);
    assert_eq!(parse_duration("P1W"), Some(604_800));
    assert_eq!(parse_duration("-PT15M"), Some(-900));
    let rec = event().replace("SUMMARY", "RRULE:FREQ=WEEKLY\r\nSUMMARY");
    assert_eq!(facts(Kind::Calendar, &rec).unwrap().last, None);
}

#[test]
fn puts_deletes_and_sync_tokens() {
    let (_d, store) = store();
    ensure_defaults(&store, "eva").unwrap();
    let cal = collection(&store, "eva", Kind::Calendar, "personal").unwrap();
    let t0 = cal.sync;
    let (etag, created) = put(&store, &cal, "a.ics", event(), Expect::New).unwrap();
    assert!(created);
    assert!(matches!(
        put(&store, &cal, "a.ics", event(), Expect::New),
        Err(PutError::Store(StoreError::Precondition))
    ));
    assert!(matches!(
        put(&store, &cal, "b.ics", event(), Expect::Any),
        Err(PutError::UidConflict(u)) if u == "a.ics"
    ));
    let (etag2, created) = put(&store, &cal, "a.ics", event(), Expect::Etag(&etag)).unwrap();
    assert!(!created);
    assert_eq!(etag, etag2, "same text, same etag");
    let cal = collection(&store, "eva", Kind::Calendar, "personal").unwrap();
    let mid = cal.sync;
    let ch = Changed::changes_since(&store, &cal, t0).unwrap().unwrap();
    assert_eq!(ch.changed, vec!["a.ics".to_owned()]);
    assert!(matches!(
        delete_object(&store, &cal, "a.ics", Some("\"nope\"")),
        Err(StoreError::Precondition)
    ));
    delete_object(&store, &cal, "a.ics", None).unwrap();
    let cal = collection(&store, "eva", Kind::Calendar, "personal").unwrap();
    let ch = Changed::changes_since(&store, &cal, mid).unwrap().unwrap();
    assert_eq!(ch.deleted, vec!["a.ics".to_owned()]);
    assert_eq!(ch.changed, [] as [std::string::String; 0]);
    assert_eq!(
        Changed::changes_since(&store, &cal, cal.sync + 5).unwrap(),
        None
    );

    let tasks = create(
        &store,
        "eva",
        Kind::Calendar,
        "tasks",
        &CollectionFields {
            components: Some("VTODO".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(matches!(
        put(&store, &tasks, "e.ics", event(), Expect::Any),
        Err(PutError::Unsupported)
    ));
    assert!(matches!(
        create(
            &store,
            "eva",
            Kind::Calendar,
            "tasks",
            &CollectionFields::default()
        ),
        Err(StoreError::Exists)
    ));
    assert!(matches!(
        create(
            &store,
            "eva",
            Kind::Calendar,
            "../x",
            &CollectionFields::default()
        ),
        Err(StoreError::BadName)
    ));
}
