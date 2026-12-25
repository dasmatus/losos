use super::*;

#[test]
fn doh_answers_carry_their_names_and_the_ad_bit() {
    let body = serde_json::json!({
        "Status": 0, "AD": true,
        "Answer": [{"name": "example.org.", "type": 16, "TTL": 300, "data": "\"ENS1 x\""}]
    });
    assert_eq!(
        parse_doh_named(&body).unwrap(),
        (
            vec![("example.org.".to_string(), 16, "\"ENS1 x\"".to_string())],
            true
        )
    );
    assert!(
        !parse_doh_named(&serde_json::json!({"Status": 3}))
            .unwrap()
            .1
    );
}

#[test]
fn doh_answers_are_read_with_nxdomain_as_empty() {
    let body = serde_json::json!({
        "Status": 0,
        "Answer": [
            {"name": "cloud.example.org", "type": 5, "TTL": 300, "data": "abc.boxes.losos.cfd."},
            {"name": "abc.boxes.losos.cfd", "type": 1, "TTL": 300, "data": "203.0.113.7"}
        ]
    });
    assert_eq!(
        parse_doh(&body).unwrap(),
        vec![
            (5, "abc.boxes.losos.cfd.".to_string()),
            (1, "203.0.113.7".to_string())
        ]
    );
    assert_eq!(
        parse_doh(&serde_json::json!({"Status": 3})).unwrap(),
        vec![]
    );
    assert!(parse_doh(&serde_json::json!({"Status": 2})).is_err());
    assert!(parse_doh(&serde_json::json!({})).is_err());
}

#[test]
fn txt_presentation_form_is_unquoted_and_joined() {
    assert_eq!(txt_text("\"losos-domain-v1=ab\""), "losos-domain-v1=ab");
    assert_eq!(txt_text("\"losos-\" \"domain\""), "losos-domain");
    assert_eq!(txt_text("plain"), "plain");
    assert_eq!(txt_text("\"a\\\"b\""), "a\"b");
    assert_eq!(txt_strings("\"losos-\" \"domain\""), ["losos-", "domain"]);
    assert_eq!(txt_strings("\"\""), [""]);
    assert_eq!(txt_strings("plain"), ["plain"]);
}
