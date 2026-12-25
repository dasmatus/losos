use super::*;

#[test]
fn filters_are_saved_as_the_active_script_and_read_back() {
    let mut s = Fake::new();
    assert_eq!(get_filters(&mut s).unwrap(), json!({ "filters": [] }));
    let saved = put_filters(&mut s, &json!({ "filters": [eva(Some("i"))] })).unwrap();
    assert!(
        s.sieve()
            .contains(r#"fileinto :mailboxid "i" "LosOS box";"#),
        "{}",
        s.sieve()
    );
    assert_eq!(get_filters(&mut s).unwrap(), saved);
    // A second save replaces the same script.
    put_filters(&mut s, &json!({ "filters": [] })).unwrap();
    assert_eq!(get_filters(&mut s).unwrap(), json!({ "filters": [] }));
    assert_eq!(
        put_filters(&mut s, &json!({ "filters": [eva(Some("zz"))] }))
            .unwrap_err()
            .status(),
        400
    );
}

#[test]
fn deleting_a_folder_turns_off_the_filters_that_filed_into_it() {
    let mut s = Fake::new();
    let mut flagging = eva(Some("i"));
    flagging["flag"] = json!(true);
    flagging["name"] = json!("Flag Eva");
    let other = eva(Some("h"));
    put_filters(
        &mut s,
        &json!({ "filters": [eva(Some("i")), flagging, other] }),
    )
    .unwrap();
    delete_folder(&mut s, "i").unwrap();
    let f = get_filters(&mut s).unwrap();
    assert_eq!(f["filters"][0]["enabled"], false);
    assert_eq!(f["filters"][0]["moveTo"], Value::Null);
    assert_eq!(f["filters"][1]["enabled"], true);
    assert_eq!(f["filters"][1]["moveTo"], Value::Null);
    assert_eq!(f["filters"][2]["moveTo"], "h");
    assert!(!s.sieve().contains("\"i\""), "{}", s.sieve());
    // The list the page holds now saves as it is.
    put_filters(&mut s, &f).unwrap();
}
