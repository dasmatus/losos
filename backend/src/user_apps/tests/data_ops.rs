use super::*;

#[test]
fn a_refused_write_is_the_owners_to_fix_and_saves_nothing() {
    let mut l = FakeLosos::default();
    cmd_put(&mut l, &draft("A", notes_source())).unwrap();
    let add = |collection: &str| {
        DataOp::parse(&json!({"op": "add", "collection": collection, "value": {}})).unwrap()
    };
    cmd_data_op(&mut l, "u1", &add("notes")).unwrap();
    let before = cmd_data(&mut l, "u1").unwrap();
    let e = cmd_data_op(&mut l, "u1", &add("no tes")).unwrap_err();
    assert!(message(&e).contains("letters, digits"));
    assert_eq!(cmd_data(&mut l, "u1").unwrap(), before);
}
