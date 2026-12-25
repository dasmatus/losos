use super::*;

#[test]
fn an_app_is_saved_compiled_and_listed_without_its_code() {
    let mut l = FakeLosos::default();
    let saved = cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    assert_eq!(saved["app"]["id"], "u1");
    assert!(saved["app"]["code"]
        .as_str()
        .unwrap()
        .contains("window.LosOS.mount(App)"));
    assert_eq!(saved["problems"], json!([]));
    let list = cmd_list(&mut l).unwrap();
    assert_eq!(list["apps"][0]["name"], "Notes");
    assert!(list["apps"][0].get("code").is_none());
    let one = cmd_get(&mut l, "u1").unwrap().unwrap();
    assert_eq!(one["app"]["source"], notes_source());
}

#[test]
fn a_new_version_keeps_the_id_and_the_data() {
    let mut l = FakeLosos::default();
    cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    let add =
        DataOp::parse(&json!({"op": "add", "collection": "notes", "value": {"text": "milk"}}))
            .unwrap();
    cmd_data_op(&mut l, "u1", &add).unwrap();
    let mut next = draft("Notes 2", notes_source());
    next.set_id(Some("u1".into()));
    let saved = cmd_put(&mut l, &next).unwrap();
    assert_eq!(saved["app"]["id"], "u1");
    assert_eq!(saved["app"]["name"], "Notes 2");
    let data = cmd_data(&mut l, "u1").unwrap().unwrap();
    assert_eq!(data["collections"]["notes"][0]["text"], "milk");
}

#[test]
fn source_that_does_not_compile_is_refused_with_the_line() {
    let mut l = FakeLosos::default();
    let e = cmd_put(
        &mut l,
        &draft("Broken", "function App() { return <Page>; }"),
    )
    .unwrap_err();
    assert!(
        message(&e).starts_with("the app does not compile. Line 1"),
        "{}",
        message(&e)
    );
    assert_eq!(
        cmd_list(&mut l).unwrap()["apps"]
            .as_array()
            .unwrap()
            .as_slice()
            .len(),
        0
    );
}

#[test]
fn source_with_problems_is_saved_and_the_problems_returned() {
    let mut l = FakeLosos::default();
    let saved = cmd_put(
        &mut l,
        &draft(
            "Grid",
            "function App() { return <Page><DataGrid /></Page>; }",
        ),
    )
    .unwrap();
    assert!(saved["problems"][0].as_str().unwrap().contains("DataGrid"));
}

#[test]
fn names_and_counts_are_bounded() {
    let mut l = FakeLosos::default();
    assert_eq!(
        message(&cmd_put(&mut l, &draft(" ", notes_source())).unwrap_err()),
        "give the app a name"
    );
    for i in 0..Limit::Apps.size() {
        cmd_put(&mut l, &draft(&format!("App {i}"), notes_source())).unwrap();
    }
    let e = cmd_put(&mut l, &draft("One more", notes_source())).unwrap_err();
    assert!(message(&e).contains("at most 24 apps"));
}

#[test]
fn data_is_added_updated_replaced_removed_and_kept_per_app() {
    let mut l = FakeLosos::default();
    cmd_put(&mut l, &draft("A", notes_source())).unwrap();
    cmd_put(&mut l, &draft("B", notes_source())).unwrap();
    let op = |doc: Value| DataOp::parse(&doc).unwrap();
    let added = cmd_data_op(
        &mut l,
        "u1",
        &op(json!({"op": "add", "collection": "notes", "value": {"text": "milk", "done": false}})),
    )
    .unwrap()
    .unwrap();
    let id = added["item"]["id"].as_str().unwrap().to_string();
    assert!(added["item"]["createdAt"].is_u64());
    let updated = cmd_data_op(&mut l, "u1", &op(json!({"op": "update", "collection": "notes", "id": id, "value": {"done": true, "id": "x"}}))).unwrap().unwrap();
    assert_eq!(updated["item"]["done"], true);
    assert_eq!(updated["item"]["id"], id.as_str(), "the id is the box's");
    cmd_data_op(
        &mut l,
        "u1",
        &op(json!({"op": "set", "key": "count", "value": 3})),
    )
    .unwrap();
    let replaced = cmd_data_op(&mut l, "u1", &op(json!({"op": "replace", "collection": "cards", "items": [{"id": "keep", "t": 1}, {"t": 2}]}))).unwrap().unwrap();
    assert_eq!(replaced["items"][0]["id"], "keep");
    assert!(replaced["items"][1]["id"]
        .as_str()
        .unwrap()
        .starts_with('i'));
    let data = cmd_data(&mut l, "u1").unwrap().unwrap();
    assert_eq!(data["stored"]["count"], 3);
    assert_eq!(data["collections"]["notes"][0]["done"], true);
    assert_eq!(
        cmd_data(&mut l, "u2").unwrap().unwrap()["collections"],
        json!({})
    );
    let removed = cmd_data_op(
        &mut l,
        "u1",
        &op(json!({"op": "remove", "collection": "notes", "id": id})),
    )
    .unwrap()
    .unwrap();
    assert_eq!(removed["removed"], true);
    assert_eq!(
        cmd_data(&mut l, "u1").unwrap().unwrap()["collections"]["notes"],
        json!([])
    );
}

#[test]
fn data_of_an_app_the_box_does_not_have_is_none_and_deleting_drops_it() {
    let mut l = FakeLosos::default();
    let add = DataOp::parse(&json!({"op": "add", "collection": "notes", "value": {}})).unwrap();
    assert!(cmd_data_op(&mut l, "u1", &add).unwrap().is_none());
    cmd_put(&mut l, &draft("A", notes_source())).unwrap();
    cmd_data_op(&mut l, "u1", &add).unwrap();
    assert_eq!(cmd_delete(&mut l, "u1").unwrap()["deleted"], true);
    assert!(cmd_data(&mut l, "u1").unwrap().is_none());
    assert!(l.app_data().is_empty());
    assert_eq!(cmd_delete(&mut l, "u1").unwrap()["deleted"], false);
}
