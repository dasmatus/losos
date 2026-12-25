use super::*;

fn png() -> Vec<u8> {
    let img = image::RgbImage::from_pixel(300, 200, image::Rgb([200, 80, 40]));
    let mut out = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

#[test]
fn a_contact_made_here_is_a_card_in_the_first_address_book() {
    let (_d, s) = store();
    let saved = save(
        &s,
        "eva",
        None,
        contact("Jana Kováčová", "jana@example.org"),
        &Photo::Keep,
    )
    .unwrap();
    let book = pim::collection(&s, "eva", Kind::AddressBook, "contacts").unwrap();
    let objects = pim::objects(&s, &book).unwrap();
    assert_eq!(objects.len(), 1);
    assert!(std::path::Path::new(objects[0].uri())
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("vcf")));
    assert!(objects[0].data().contains("FN:Jana Kováčová\r\n"));
    assert!(objects[0].data().contains("VERSION:3.0\r\n"));
    assert_eq!(saved.id, objects[0].id().to_string());
    assert_eq!(saved.book, "Contacts");
    assert!(saved.contact.uid().starts_with("urn:uuid:"));
    // Someone else asking for it by ID finds nothing.
    assert!(matches!(
        get(&s, "matus", &saved.id),
        Err(ContactsError::NotFound)
    ));
}

#[test]
fn an_edit_keeps_what_a_phone_wrote_and_its_book() {
    let (_d, s) = store();
    let other = pim::create(
        &s,
        "eva",
        Kind::AddressBook,
        "family",
        &pim::CollectionFields::default().with_name(Some("Family".into())),
    )
    .unwrap();
    let card = concat!(
        "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:phone-1\r\nFN:Tomáš Bielik\r\n",
        "item1.EMAIL:tomas@example.org\r\nitem1.X-ABLabel:Club\r\n",
        "CATEGORIES:Cycling\r\nX-PHONETIC-FIRST-NAME:Tomasch\r\n",
        "IMPP:xmpp:tomas@example.org\r\nEND:VCARD\r\n"
    );
    pim::put(&s, &other, "phone-1.vcf", card, Expect::New).unwrap();
    let listed = list(&s, "eva").unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].book, "Family");
    assert_eq!(*listed[0].contact.tags(), ["Cycling"]);
    let mut c = listed[0].contact.clone();
    c.set_title("Captain".into());
    save(&s, "eva", Some(&listed[0].id), c, &Photo::Keep).unwrap();
    let after = pim::object(&s, &other, "phone-1.vcf").unwrap().into_data();
    assert!(after.contains("VERSION:4.0\r\n"), "{after}");
    assert!(after.contains("TITLE:Captain\r\n"), "{after}");
    assert!(after.contains("CATEGORIES:Cycling\r\n"), "{after}");
    assert!(
        after.contains("X-PHONETIC-FIRST-NAME:Tomasch\r\n"),
        "{after}"
    );
    assert!(after.contains("IMPP:xmpp:tomas@example.org\r\n"), "{after}");
    assert!(after.contains("UID:phone-1\r\n"), "{after}");
    assert!(!after.contains("X-ABLabel"), "{after}");
    assert_eq!(after.matches("EMAIL").count(), 1, "{after}");
    assert_eq!(after.matches("BEGIN:VCARD").count(), 1, "{after}");
}

#[test]
fn an_edit_over_a_card_that_changed_meanwhile_is_refused() {
    let (_d, s) = store();
    let saved = save(
        &s,
        "eva",
        None,
        contact("Ondrej", "o@example.org"),
        &Photo::Keep,
    )
    .unwrap();
    let first = get(&s, "eva", &saved.id).unwrap();
    // The phone syncs a change in between.
    let book = pim::collection(&s, "eva", Kind::AddressBook, "contacts").unwrap();
    let changed = first.card.replace("FN:Ondrej", "FN:Ondrej Rak");
    pim::put(&s, &book, &first.uri, &changed, Expect::Any).unwrap();
    let c = first.contact.clone();
    let r = (|| -> Result<()> {
        let out = Out::build()
            .contact(&c)
            .uid(c.uid())
            .updated_ms(0)
            .photo(None)
            .done();
        let text = out.rewrite(&first.card, Version::V3, true);
        pim::put(&s, &book, &first.uri, &text, Expect::Etag(&first.etag))?;
        Ok(())
    })();
    assert!(matches!(r, Err(ContactsError::Changed)));
}

#[test]
fn photos_are_served_small_and_kept_through_an_edit() {
    let (_d, s) = store();
    let saved = save(
        &s,
        "eva",
        None,
        contact("Eva", "eva@example.org"),
        &Photo::Keep,
    )
    .unwrap();
    assert!(saved.photo.is_none());
    let with = save(
        &s,
        "eva",
        Some(&saved.id),
        saved.contact.clone(),
        &Photo::Set(png()),
    )
    .unwrap();
    assert!(with
        .photo
        .as_deref()
        .unwrap()
        .starts_with("/cloud/api/contacts/"));
    let jpeg = photo(&s, "eva", &saved.id).unwrap();
    assert_eq!(&jpeg[..3], b"\xff\xd8\xff");
    let img = image::load_from_memory(&jpeg).unwrap();
    assert_eq!((img.width(), img.height()), (PHOTO_SIDE, PHOTO_SIDE));
    let mut c = with.contact.clone();
    c.set_note("Bread on Fridays".into());
    let kept = save(&s, "eva", Some(&saved.id), c, &Photo::Keep).unwrap();
    assert!(kept.photo.is_some());
    let gone = save(&s, "eva", Some(&saved.id), kept.contact, &Photo::Remove).unwrap();
    assert!(gone.photo.is_none());
    assert!(matches!(
        photo(&s, "eva", &saved.id),
        Err(ContactsError::NotFound)
    ));
}
