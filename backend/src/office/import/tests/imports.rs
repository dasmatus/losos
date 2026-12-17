use super::*;

fn source_store() -> (tempfile::TempDir, DirStore, String) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("Trips")).unwrap();
    std::fs::write(dir.path().join("Trips/Trip.docx"), b"source").unwrap();
    let id = DirStore::id_for("Trips/Trip.docx");
    let store = DirStore::new(dir.path());
    (dir, store, id)
}

#[test]
fn an_import_packs_its_pictures_and_leaves_no_sibling_files() {
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("Trips")).unwrap();
    std::fs::write(dir.path().join("Trips/Trip.pptx"), b"source").unwrap();
    let store = DirStore::new(dir.path());
    let id = DirStore::id_for("Trips/Trip.pptx");
    let media = BTreeMap::from([("image1.png".to_string(), "aGVsbG8=".to_string())]);
    let body = "# Trip\n\n<img src=\"image1.png\"/>\n";
    // Two imports with the same picture name both succeed.
    let first = create_imported(&store, "u", &id, "Trip.pptx", body, &media).unwrap();
    let second = create_imported(&store, "u", &id, "Trip.pptx", body, &media).unwrap();
    assert!(first.1.ends_with(".slidesx"), "{}", first.1);
    assert!(second.1.ends_with(".slidesx"), "{}", second.1);
    // The folder holds only the source and two `.slidesx` files; no
    // sibling `image1.png`.
    let mut names: Vec<String> = std::fs::read_dir(dir.path().join("Trips"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names.len(), 3, "{names:?}");
    assert!(names.contains(&"Trip.pptx".to_string()), "{names:?}");
    assert_eq!(
        names.iter().filter(|n| n.ends_with(".slidesx")).count(),
        2,
        "{names:?}"
    );
    assert!(!names.iter().any(|n| n == "image1.png"), "{names:?}");
    // Unpacking the second shows media `image1.png` and the document
    // unchanged.
    let packed = store.read("u", &second.0).unwrap();
    let package = crate::office::archive::unpack(&packed).unwrap();
    assert_eq!(
        package.media,
        vec![("image1.png".to_string(), b"hello".to_vec())],
        "{package:?}"
    );
    assert_eq!(package.document, body);
}

#[test]
fn create_refuses_untrusted_media_without_a_native_file() {
    let (dir, store, id) = source_store();
    let media = BTreeMap::from([("../evil.png".to_string(), "aGVsbG8=".to_string())]);
    assert!(matches!(
        create_imported(&store, "u", &id, "Trip.docx", "# Trip\n", &media),
        Err(CreateError::Import(ImportError::InvalidMediaName(_)))
    ));
    assert!(!dir.path().join("Trips/Trip.paperx").exists());
}

#[test]
fn validate_body_refuses_empty_raw_and_lossy_documents() {
    assert!(validate_body("# Trip\n").is_ok());
    assert!(matches!(validate_body(" \n"), Err(ImportError::EmptyBody)));
    assert!(matches!(
        validate_body("<w-t>Trip</w-t>"),
        Err(ImportError::RawMarkup)
    ));
    assert!(matches!(
        validate_body("Imported from Trip.docx. Formatting was not preserved."),
        Err(ImportError::LossyNotice)
    ));
    assert!(matches!(
        validate_body(&"x".repeat(MAX_MDX + 1)),
        Err(ImportError::BodyTooLarge)
    ));
}

#[test]
fn a_real_powerpoint_deck_is_prepared_with_every_slide_and_picture() {
    let bytes = include_bytes!("../../fixtures/deck.pptx");
    let prepared = prepare_office_import("Udalosti zo zivota itakov IV_OST.pptx", bytes)
        .expect("a real python-pptx deck must prepare");
    assert_eq!(prepared.target, "slides");
    let html = &prepared.html;
    let mut last = 0usize;
    for n in 1..=4 {
        let needle = format!("data-losos-slide=\"{n}\"");
        let at = html
            .find(&needle)
            .unwrap_or_else(|| panic!("missing {needle}: {html}"));
        assert!(at > last, "{needle} came too early: {html}");
        last = at;
    }
    for media in [
        "data-losos-media=\"ppt/media/image1.png\"",
        "data-losos-media=\"ppt/media/image2.png\"",
        "data-losos-media=\"ppt/media/image3.png\"",
    ] {
        assert!(html.contains(media), "missing {media}: {html}");
    }
    assert!(
        html.contains("data-losos-part=\"ppt/notesSlides/notesSlide1.xml\""),
        "{html}"
    );
}
