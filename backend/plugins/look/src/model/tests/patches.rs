use super::*;
use alloc::{string::ToString, vec};

#[test]
fn whose_comes_from_the_caller() {
    use losos_plugin::{Person, Principal};
    let p = |name: &str, groups: &[&str]| {
        Principal::Person(Person {
            name: name.to_string(),
            display_name: name.to_string(),
            groups: groups.iter().map(|g| (*g).to_string()).collect(),
            admin: false,
        })
    };
    assert_eq!(Whose::of(&Principal::Spare).unwrap(), Whose::Box);
    assert_eq!(Whose::of(&Principal::Anonymous).unwrap(), Whose::Box);
    assert_eq!(
        Whose::of(&p("ada", &["losos-look"])).unwrap(),
        person("ada")
    );
    assert_eq!(
        Whose::of(&p("ola", &["losos-admins", Whose::owner_group()])).unwrap(),
        owner("ola")
    );
    for bad in ["", "../etc", "Ada", "a/b", "1ada", ".hidden"] {
        assert!(Whose::of(&p(bad, &[])).is_err(), "{bad}");
    }
}

#[test]
fn an_upload_that_is_not_a_picture_is_refused_and_nothing_is_written() {
    let mut l = Mem::default();
    let err = cmd_upload_background(&mut l, &Whose::Box, b"<svg/>").unwrap_err();
    assert!(err.downcast_ref::<Invalid>().is_some(), "{err}");
    assert!(l.pictures.is_empty());
    assert_eq!(l.look.background, Background::default());

    let big = vec![0u8; MAX_IMAGE_BYTES + 1];
    let err = cmd_upload_background(&mut l, &person("ada"), &big).unwrap_err();
    assert!(err.downcast_ref::<Invalid>().is_some(), "{err}");
    assert!(l.pictures.is_empty());
    assert!(l.people.is_empty());
}

#[test]
fn picking_a_shipped_picture_drops_the_upload() {
    let mut l = Mem::default();
    cmd_upload_background(&mut l, &Whose::Box, png()).unwrap();
    let patch = LookPatch {
        background: Some(BackgroundChoice::Shipped("dusk".to_string())),
        veil: None,
    };
    let doc = cmd_patch_look(&mut l, &Whose::Box, &patch).unwrap();
    assert_eq!(doc["background"]["kind"], "shipped");
    assert_eq!(doc["background"]["name"], "dusk");
    assert!(l.box_picture().is_none(), "the upload should be removed");
    assert!(cmd_read_background(&mut l, None).unwrap().is_none());
}

#[test]
fn a_picture_the_box_does_not_ship_is_refused() {
    let mut l = Mem::default();
    let patch = LookPatch {
        background: Some(BackgroundChoice::Shipped("../etc/passwd".to_string())),
        veil: None,
    };
    let err = cmd_patch_look(&mut l, &person("ada"), &patch).unwrap_err();
    assert!(err.downcast_ref::<Invalid>().is_some(), "{err}");
    assert!(l.people.is_empty());
}

#[test]
fn the_veil_is_clamped_to_the_readable_range() {
    let mut l = Mem::default();
    let ok = LookPatch {
        background: None,
        veil: Some(35),
    };
    assert_eq!(
        cmd_patch_look(&mut l, &Whose::Box, &ok).unwrap()["veil"],
        35
    );
    for bad in [0u8, MIN_VEIL - 1, MAX_VEIL + 1, 200] {
        let patch = LookPatch {
            background: None,
            veil: Some(bad),
        };
        let err = cmd_patch_look(&mut l, &Whose::Box, &patch).unwrap_err();
        assert!(err.downcast_ref::<Invalid>().is_some(), "{bad}: {err}");
    }
    assert_eq!(l.look.veil, 35, "a refused patch changes nothing");
}

#[test]
fn patches_are_read_strictly() {
    assert_eq!(
        parse_patch(&json!({ "background": { "kind": "none" } })),
        Some(LookPatch {
            background: Some(BackgroundChoice::None),
            veil: None
        })
    );
    assert_eq!(
        parse_patch(&json!({ "background": { "kind": "shipped", "name": "tide" }, "veil": 40 })),
        Some(LookPatch {
            background: Some(BackgroundChoice::Shipped("tide".to_string())),
            veil: Some(40)
        })
    );
    let veil = json!({ "background": null, "veil": 40 });
    assert_eq!(parse_patch(&veil).unwrap().veil, Some(40));
    assert_eq!(parse_patch(&json!({ "veil": null })), None);
    assert_eq!(parse_patch(&json!({})), None);
    assert_eq!(
        parse_patch(&json!({ "background": { "kind": "upload" } })),
        None
    );
    assert_eq!(
        parse_patch(&json!({ "background": { "kind": "shipped" } })),
        None
    );
    assert_eq!(parse_patch(&json!({ "veil": "sixty" })), None);
    assert_eq!(parse_patch(&json!({ "veil": -1 })), None);
    assert_eq!(parse_patch(&json!([])), None);
}
