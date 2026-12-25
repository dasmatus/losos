use super::*;
use losos_documents_core::contacts::Ranked;

#[test]
fn tags_are_created_and_changed_through_the_tag_calls() {
    let (_d, s) = store();
    let made = save(
        &s,
        "eva",
        None,
        contact("Jana Kováčová", "jana@example.org")
            .with_name("Jana Kováčová".into())
            .with_tags(vec![
                "  Family ".into(),
                "family".into(),
                "Book club".into(),
            ]),
        &Photo::Keep,
    )
    .unwrap();
    assert_eq!(*made.contact.tags(), ["Family", "Book club"]);
    assert!(get(&s, "eva", &made.id)
        .unwrap()
        .card
        .contains("CATEGORIES:Family,Book club\r\n"));

    let added = change_tags(&s, "eva", &made.id, TagChange::Add, vec!["Work".into()]).unwrap();
    assert_eq!(*added.contact.tags(), ["Family", "Book club", "Work"]);
    // Adding one that is already there does not double it.
    let again = change_tags(&s, "eva", &made.id, TagChange::Add, vec!["work".into()]).unwrap();
    assert_eq!(*again.contact.tags(), ["Family", "Book club", "Work"]);

    let removed = change_tags(
        &s,
        "eva",
        &made.id,
        TagChange::Remove,
        vec!["family".into()],
    )
    .unwrap();
    assert_eq!(*removed.contact.tags(), ["Book club", "Work"]);

    let set = change_tags(&s, "eva", &made.id, TagChange::Set, vec!["Only".into()]).unwrap();
    assert_eq!(*set.contact.tags(), ["Only"]);
    let cleared = change_tags(&s, "eva", &made.id, TagChange::Set, vec![]).unwrap();
    assert_eq!(*cleared.contact.tags(), [] as [std::string::String; 0]);
    assert!(!get(&s, "eva", &made.id)
        .unwrap()
        .card
        .contains("CATEGORIES"));
}

#[test]
fn an_import_updates_by_uid_and_by_name_and_address_across_books() {
    let (_d, s) = store();
    let family = pim::create(
        &s,
        "eva",
        Kind::AddressBook,
        "family",
        &pim::CollectionFields::default(),
    )
    .unwrap();
    pim::put(
        &s,
        &family,
        "a.vcf",
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:a-1\r\nFN:Jana\r\nCATEGORIES:Kin\r\nEND:VCARD\r\n",
        Expect::New,
    )
    .unwrap();
    save(
        &s,
        "eva",
        None,
        contact("Peter Dlhý", "peter@example.org"),
        &Photo::Keep,
    )
    .unwrap();
    let file = concat!(
        "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:a-1\r\nFN:Jana Kováčová\r\nEND:VCARD\r\n",
        "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Peter Dlhý\r\nEMAIL:peter@example.org\r\nTITLE:Baker\r\nEND:VCARD\r\n",
        "BEGIN:VCARD\r\nVERSION:2.1\r\nN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Rak;Ondrej\r\nTEL;CELL:+421 900 1\r\nEND:VCARD\r\n",
        "BEGIN:VCARD\r\nVERSION:3.0\r\nEND:VCARD\r\n",
    );
    let r = import(&s, "eva", file.as_bytes()).unwrap();
    assert_eq!(
        r,
        Report {
            added: 1,
            updated: 2,
            skipped: 1,
            ..Report::default()
        }
    );
    let again = import(&s, "eva", file.as_bytes()).unwrap();
    assert_eq!((again.added, again.updated), (0, 3));
    let all = list(&s, "eva").unwrap();
    let names: Vec<&str> = all.iter().map(|x| x.contact.name().as_str()).collect();
    assert_eq!(names, ["Jana Kováčová", "Ondrej Rak", "Peter Dlhý"]);
    assert_eq!(*all[0].contact.tags(), ["Kin"]);
    // Jana stayed in her book with her category; Peter got his title.
    let jana = pim::object(&s, &family, "a.vcf").unwrap().into_data();
    assert!(jana.contains("FN:Jana Kováčová\r\n") && jana.contains("CATEGORIES:Kin\r\n"));
    assert_eq!(*all[2].contact.title(), "Baker");
    // The 2.1 card is stored as 3.0.
    let ondrej = get(&s, "eva", &all[1].id).unwrap();
    assert!(ondrej.card.contains("VERSION:3.0\r\n"));
    assert!(!ondrej.card.contains("QUOTED-PRINTABLE"));
}

#[test]
fn export_writes_the_picked_cards_in_the_version_asked() {
    let (_d, s) = store();
    let a = save(
        &s,
        "eva",
        None,
        contact("Alena", "a@example.org"),
        &Photo::Keep,
    )
    .unwrap();
    save(
        &s,
        "eva",
        None,
        contact("Boris", "b@example.org"),
        &Photo::Keep,
    )
    .unwrap();
    let all = export(&s, "eva", None, Version::V4).unwrap();
    assert_eq!(all.matches("BEGIN:VCARD").count(), 2);
    assert!(all.contains("VERSION:4.0"));
    let one = export(&s, "eva", Some(std::slice::from_ref(&a.id)), Version::V3).unwrap();
    assert_eq!(one.matches("BEGIN:VCARD").count(), 1);
    assert!(one.contains("FN:Alena"));
    assert!(matches!(
        export(&s, "eva", Some(&["999".into()]), Version::V3),
        Err(ContactsError::NotFound)
    ));
}

#[test]
fn suggest_ranks_folds_accents_and_names_the_matrix_ids_it_knows() {
    let (_d, s) = store();
    let mut eva = contact("Eva Nováková", "eva@example.org");
    eva.set_matrix("@eva:box.local".into());
    save(&s, "eva", None, eva, &Photo::Keep).unwrap();
    save(
        &s,
        "eva",
        None,
        contact("Jana Kováčová", "jana@example.org"),
        &Photo::Keep,
    )
    .unwrap();
    let names = |q: &str, w: Want| -> Vec<String> {
        let mut m = suggest(&s, "eva", q, w).unwrap().into_matches();
        m.sort_by_key(Ranked::rank);
        m.into_iter()
            .map(|r| r.suggestion().name().clone())
            .collect()
    };
    assert_eq!(names("kov", Want::Any), ["Jana Kováčová", "Eva Nováková"]);
    assert_eq!(names("", Want::Matrix), ["Eva Nováková"]);
    assert_eq!(names("", Want::Box), [] as [std::string::String; 0]);
    let m = suggest(&s, "eva", "", Want::Any).unwrap();
    assert_eq!(*m.known_matrix_ids(), ["@eva:box.local"]);
}
