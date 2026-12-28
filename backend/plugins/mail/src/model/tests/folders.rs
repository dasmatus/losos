use super::*;
use alloc::{format, string::ToString, vec};

#[test]
fn a_folder_is_made_at_the_top_or_inside_another() {
    let mut s = Fake::new();
    let top = create_folder(&mut s, &json!({ "name": " Receipts " })).unwrap();
    assert_eq!(named(&s, "Receipts").parent_id, None);
    assert_eq!(top["id"], json!(named(&s, "Receipts").id));
    create_folder(&mut s, &json!({ "name": "2026", "parentId": "h" })).unwrap();
    assert_eq!(named(&s, "2026").parent_id.as_deref(), Some("h"));
}

#[test]
fn a_folder_name_is_checked_and_a_twin_refused() {
    let mut s = Fake::new();
    for (doc, status) in [
        (json!({ "name": "" }), 400),
        (json!({ "name": "a/b" }), 400),
        (json!({ "name": "a\nb" }), 400),
        (json!({ "name": "x".repeat(MAX_NAME + 1) }), 400),
        (json!({ "name": "Ok", "parentId": "zz" }), 404),
        (json!({ "name": "Ok", "parentId": 3 }), 400),
        (json!({ "name": "Projects" }), 409),
    ] {
        assert_eq!(
            create_folder(&mut s, &doc).unwrap_err().status(),
            status,
            "{doc}"
        );
    }
    let twin = create_folder(&mut s, &json!({ "name": "Projects" })).unwrap_err();
    assert!(
        twin.message()
            .contains("already a folder called “Projects”"),
        "{twin}"
    );
    assert_eq!(twin.code(), Some("exists"));
}

#[test]
fn a_folder_is_renamed_and_moved_but_never_into_itself() {
    let mut s = Fake::new();
    update_folder(&mut s, "i", &json!({ "name": "Box" })).unwrap();
    assert_eq!(named(&s, "Box").id, "i");
    update_folder(&mut s, "i", &json!({ "parentId": null })).unwrap();
    assert_eq!(named(&s, "Box").parent_id, None);
    update_folder(&mut s, "i", &json!({ "parentId": "h" })).unwrap();
    let into_child = update_folder(&mut s, "h", &json!({ "parentId": "i" })).unwrap_err();
    assert_eq!(
        (into_child.status(), into_child.code()),
        (409, Some("loop"))
    );
    update_folder(&mut s, "i", &json!({ "name": null, "parentId": "h" })).unwrap();
    assert_eq!(named(&s, "Box").id, "i");
    assert_eq!(
        update_folder(&mut s, "h", &json!({ "parentId": "h" }))
            .unwrap_err()
            .status(),
        409
    );
    assert_eq!(
        update_folder(&mut s, "h", &json!({})).unwrap_err().status(),
        400
    );
}

#[test]
fn mails_own_folders_stay_put() {
    let mut s = Fake::new();
    assert_eq!(
        update_folder(&mut s, "a", &json!({ "name": "Mine" }))
            .unwrap_err()
            .status(),
        403
    );
    assert_eq!(delete_folder(&mut s, "b").unwrap_err().status(), 403);
    assert_eq!(delete_folder(&mut s, "zz").unwrap_err().status(), 404);
    assert!(s.calls.iter().all(|c| c == "Mailbox/get"), "{:?}", s.calls);
}

#[test]
fn a_folder_with_folders_inside_is_refused() {
    let mut s = Fake::new();
    let r = delete_folder(&mut s, "h").unwrap_err();
    assert_eq!(r.status(), 409);
    assert!(
        r.message().contains("“Projects” has folders inside it"),
        "{r}"
    );
}

#[test]
fn deleting_a_folder_bins_its_mail_first() {
    let mut s = Fake::new();
    for n in 0..(BATCH + 3) {
        s.mail.insert(format!("m{n}"), vec!["i".into()]);
    }
    // In two folders at once: it leaves this one and keeps the other.
    s.mail.insert("both".into(), vec!["i".into(), "a".into()]);
    let r = delete_folder(&mut s, "i").unwrap();
    assert_eq!(r["moved"], BATCH + 4);
    assert!(s.boxes.iter().all(|b| b.id != "i"));
    assert_eq!(s.mail["m0"], vec!["b".to_string()]);
    assert_eq!(s.mail["both"], vec!["a".to_string(), "b".to_string()]);
    assert_eq!(s.calls.iter().filter(|c| *c == "Email/set").count(), 2);
}
