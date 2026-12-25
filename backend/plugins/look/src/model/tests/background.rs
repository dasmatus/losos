use super::*;

#[test]
fn a_fresh_box_has_the_moving_pixels() {
    let mut l = Mem::default();
    let doc = cmd_look(&mut l, &Whose::Box).unwrap();
    assert_eq!(doc["background"], pixels());
    assert_eq!(doc["veil"], DEFAULT_VEIL);
    assert_eq!(doc["personal"], false);
    assert_eq!(doc["widgets"].as_array().unwrap().len(), 0);
    assert_eq!(doc["shipped"][0], "tide");
    assert_eq!(doc["limits"]["widgets"], MAX_WIDGETS);
}

#[test]
fn sniffing_reads_the_bytes_not_the_label() {
    assert_eq!(sniff_image(png()), Some("image/png"));
    assert_eq!(sniff_image(jpeg()), Some("image/jpeg"));
    assert_eq!(sniff_image(b"GIF89a..."), Some("image/gif"));
    assert_eq!(sniff_image(webp()), Some("image/webp"));
    assert_eq!(
        sniff_image(b"<svg xmlns='http://www.w3.org/2000/svg'/>"),
        None
    );
    assert_eq!(sniff_image(b"RIFF\x00\x00\x00\x00WAVE"), None);
    assert_eq!(sniff_image(b""), None);
}

#[test]
fn an_upload_is_stored_versioned_and_served_back() {
    let mut l = Mem::default();
    let doc = cmd_upload_background(&mut l, &Whose::Box, png()).unwrap();
    assert_eq!(doc["background"]["kind"], "upload");
    assert_eq!(doc["background"]["version"], 1);
    assert_eq!(doc["background"]["contentType"], "image/png");
    assert_eq!(doc["background"]["url"], "/api/look/background?v=1");
    assert_eq!(l.box_picture(), Some(png()));

    let (content_type, bytes) = cmd_read_background(&mut l, None).unwrap().unwrap();
    assert_eq!(content_type, "image/png");
    assert_eq!(bytes, png());

    // A replacement is a new URL, so no cache serves the old picture.
    let doc = cmd_upload_background(&mut l, &Whose::Box, jpeg()).unwrap();
    assert_eq!(doc["background"]["version"], 2);
    assert_eq!(doc["background"]["url"], "/api/look/background?v=2");
    assert_eq!(l.box_picture(), Some(jpeg()));
}

#[test]
fn each_person_has_their_own_background() {
    let mut l = Mem::default();
    let ada = person("ada");
    let bob = person("bob");
    let doc = cmd_upload_background(&mut l, &ada, png()).unwrap();
    assert_eq!(doc["personal"], true);
    assert_eq!(doc["background"]["url"], "/api/look/background/ada?v=1");
    assert_eq!(l.picture_of("ada"), Some(png()));
    let patch = LookPatch {
        background: Some(BackgroundChoice::Shipped("tide".to_string())),
        veil: Some(40),
    };
    cmd_patch_look(&mut l, &bob, &patch).unwrap();

    let a = cmd_look(&mut l, &ada).unwrap();
    assert_eq!(a["background"]["kind"], "upload");
    assert_eq!(a["veil"], DEFAULT_VEIL);
    let b = cmd_look(&mut l, &bob).unwrap();
    assert_eq!(b["background"]["name"], "tide");
    assert_eq!(b["veil"], 40);
    // Neither touched the box's own, nor the widgets they share.
    assert_eq!(
        cmd_look(&mut l, &Whose::Box).unwrap()["background"],
        pixels()
    );
    assert!(l.box_picture().is_none());

    let (_, bytes) = cmd_read_background(&mut l, Some("ada")).unwrap().unwrap();
    assert_eq!(bytes, png());
    assert!(cmd_read_background(&mut l, Some("bob")).unwrap().is_none());
    assert!(cmd_read_background(&mut l, Some("cyd")).unwrap().is_none());

    // Ada going plain drops her picture and nobody else's.
    cmd_upload_background(&mut l, &Whose::Box, jpeg()).unwrap();
    let plain = LookPatch {
        background: Some(BackgroundChoice::None),
        veil: None,
    };
    cmd_patch_look(&mut l, &ada, &plain).unwrap();
    assert!(l.picture_of("ada").is_none());
    assert_eq!(l.box_picture(), Some(jpeg()));
}

#[test]
fn the_owner_inherits_the_box_background_once() {
    let mut l = Mem::default();
    cmd_upload_background(&mut l, &Whose::Box, png()).unwrap();
    let veil = LookPatch {
        background: None,
        veil: Some(45),
    };
    cmd_patch_look(&mut l, &Whose::Box, &veil).unwrap();

    // Someone else starts on the default and is given nothing.
    let bob = cmd_look(&mut l, &person("bob")).unwrap();
    assert_eq!(bob["background"], pixels());
    assert!(l.people.is_empty(), "reading a default look writes nothing");

    // The owner's first look is a copy of the box's, picture and veil.
    let ola = owner("ola");
    let doc = cmd_look(&mut l, &ola).unwrap();
    assert_eq!(doc["background"]["kind"], "upload");
    assert_eq!(doc["background"]["url"], "/api/look/background/ola?v=1");
    assert_eq!(doc["veil"], 45);
    assert_eq!(l.picture_of("ola"), Some(png()));
    assert_eq!(
        l.box_picture(),
        Some(png()),
        "the spare key keeps the box's"
    );

    // Once: going plain sticks, and a later box picture is not copied.
    let plain = LookPatch {
        background: Some(BackgroundChoice::None),
        veil: None,
    };
    cmd_patch_look(&mut l, &ola, &plain).unwrap();
    cmd_upload_background(&mut l, &Whose::Box, jpeg()).unwrap();
    assert_eq!(
        cmd_look(&mut l, &ola).unwrap()["background"]["kind"],
        "none"
    );
    assert!(l.picture_of("ola").is_none());
}

#[test]
fn an_owner_with_a_box_picture_gone_missing_starts_on_the_default() {
    let mut l = Mem::default();
    cmd_upload_background(&mut l, &Whose::Box, png()).unwrap();
    l.pictures.clear();
    let doc = cmd_look(&mut l, &owner("ola")).unwrap();
    assert_eq!(doc["background"], pixels());
    assert_eq!(*l.people["ola"].background(), Background::default());
}

/// As an older build wrote them: plain with nobody's pick behind it.
fn plain_and_unpicked() -> Mine {
    serde_json::from_value(json!({"background": {"kind": "none"}, "veil": 60})).unwrap()
}

#[test]
fn a_plain_look_nobody_picked_becomes_the_default() {
    let written = json!({
        "version": 1, "background": {"kind": "none"}, "veil": 60, "widgets": [], "nextId": 4,
    });
    let mut l = Mem {
        look: serde_json::from_value(written).unwrap(),
        ..Mem::default()
    };
    l.people.insert("ola".to_string(), plain_and_unpicked());
    l.people.insert("bob".to_string(), plain_and_unpicked());

    for whose in [Whose::Box, owner("ola")] {
        let doc = cmd_look(&mut l, &whose).unwrap();
        assert_eq!(doc["background"], pixels());
    }
    // Only a pick ever gave anyone else a file, so Bob's plain is his own.
    let bob = cmd_look(&mut l, &person("bob")).unwrap();
    assert_eq!(bob["background"]["kind"], "none");
}

#[test]
fn a_plain_look_somebody_picked_stays() {
    let mut l = Mem::default();
    let plain = LookPatch {
        background: Some(BackgroundChoice::None),
        veil: None,
    };
    for whose in [Whose::Box, owner("ola"), person("bob")] {
        cmd_patch_look(&mut l, &whose, &plain).unwrap();
        let doc = cmd_look(&mut l, &whose).unwrap();
        assert_eq!(doc["background"]["kind"], "none");
    }
}

#[test]
fn a_gif_is_a_background() {
    let mut l = Mem::default();
    let doc = cmd_upload_background(&mut l, &person("ada"), b"GIF89a...").unwrap();
    assert_eq!(doc["background"]["contentType"], "image/gif");
}
