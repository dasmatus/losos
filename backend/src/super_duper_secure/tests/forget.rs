use super::*;

fn users_list(ids: &[i64]) -> Value {
    let users: Vec<Value> = ids
        .iter()
        .map(|id| json!({ "user": { "userId": id } }))
        .collect();
    json!({ "type": "usersList", "users": users })
}

#[test]
fn a_removed_person_loses_their_profile_and_their_line() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":4,"eva":5}"#);
    let mock = MockTransport::new(vec![
        users_list(&[4, 1, 5]),
        Fake::active(),
        json!({ "type": "cmdOk" }),
    ]);
    Bridge::new(mock.clone(), file.clone())
        .forget("alice")
        .unwrap();
    assert_eq!(
        mock.recorded(),
        vec![
            "/users".to_string(),
            "/_user 1".into(),
            "/_delete user 4 del_smp=on".into()
        ]
    );
    let saved: BTreeMap<String, i64> =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(saved, BTreeMap::from([("eva".to_string(), 5)]));
}

#[test]
fn someone_never_mapped_needs_no_call() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"eva":5}"#);
    let mock = MockTransport::new(vec![]);
    Bridge::new(mock.clone(), file).forget("alice").unwrap();
    assert_eq!(mock.recorded(), [] as [std::string::String; 0]);
}

#[test]
fn a_refused_delete_keeps_the_line() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":4}"#);
    let mock = MockTransport::new(vec![
        users_list(&[1, 4]),
        Fake::active(),
        Fake::chat_cmd_error("cantDeleteLastUser"),
    ]);
    assert!(Bridge::new(mock, file.clone()).forget("alice").is_err());
    assert!(std::fs::read_to_string(&file).unwrap().contains("alice"));
}
