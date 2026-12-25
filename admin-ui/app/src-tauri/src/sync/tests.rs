use super::*;

#[test]
fn the_page_is_told_what_to_show() {
    let off = Sync::said(&Status::default(), false);
    assert_eq!((&off["on"], &off["state"]), (&json!(false), &json!("off")));
    assert_eq!(off["label"], losos::tr!("tui.sync.turnOn"));
    // Wanted, and nothing has looked yet.
    assert_eq!(Sync::said(&Status::default(), true)["state"], "syncing");
    let failed = Status {
        stage: Stage::Failed,
        detail: Some("The box is off".into()),
        ..Status::default()
    };
    let said = Sync::said(&failed, true);
    assert_eq!(
        (&said["state"], &said["detail"]),
        (&json!("failed"), &json!("The box is off"))
    );
}
