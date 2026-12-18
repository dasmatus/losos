use super::*;

#[test]
fn data_writes_are_bounded() {
    let mut l = FakeLosos::default();
    cmd_put(&mut l, &draft("A", SOURCE)).unwrap();
    let big = "x".repeat(MAX_ITEM_BYTES);
    let e = cmd_data_op(
        &mut l,
        "u1",
        &parse_op(&json!({"op": "add", "collection": "notes", "value": {"t": big}})).unwrap(),
    )
    .unwrap_err();
    assert!(message(&e).contains("at most 32 KiB"));
    let e = cmd_data_op(
        &mut l,
        "u1",
        &parse_op(&json!({"op": "add", "collection": "no tes", "value": {}})).unwrap(),
    )
    .unwrap_err();
    assert!(message(&e).contains("letters, digits"));
    let e = cmd_data_op(
        &mut l,
        "u1",
        &parse_op(&json!({"op": "update", "collection": "notes", "id": "i9", "value": {}}))
            .unwrap(),
    )
    .unwrap_err();
    assert!(message(&e).contains("no such entry"));
    let chunk = "y".repeat(30 * 1024);
    let mut last = Ok(None);
    for _ in 0..80 {
        last = cmd_data_op(
            &mut l,
            "u1",
            &parse_op(&json!({"op": "add", "collection": "notes", "value": {"t": chunk}})).unwrap(),
        );
        if last.is_err() {
            break;
        }
    }
    assert!(message(&last.unwrap_err()).contains("at most 2 MiB"));
}

#[test]
fn an_operation_is_read_or_refused() {
    assert!(parse_op(&json!({"op": "drop"})).is_none());
    assert!(parse_op(&json!({"op": "add", "collection": "a", "value": 3})).is_none());
    assert!(parse_op(&json!({"op": "remove", "collection": "a"})).is_none());
    assert!(matches!(
        parse_op(&json!({"op": "set", "key": "k", "value": null})),
        Some(DataOp::Set { .. })
    ));
}
