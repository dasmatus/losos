use super::EdgeRequest;

#[test]
fn the_edge_gets_only_the_hash() {
    let edge = EdgeRequest("https://edge.test");
    assert_eq!(edge.url(), "https://edge.test/tang/keys");
    assert_eq!(EdgeRequest::body("ab12"), r#"{"claim":"ab12"}"#);
    assert!(EdgeRequest::curl_args().ends_with(&["--data-binary", "@-"]));
}

#[test]
fn the_claim_keeps_the_address_and_the_secret() {
    let claim: serde_json::Value =
        serde_json::from_str(&EdgeRequest::claim("https://edge.test/tang/1", "s3")).unwrap();
    assert_eq!(
        claim,
        serde_json::json!({ "url": "https://edge.test/tang/1", "claim": "s3" })
    );
}

#[test]
fn the_answer_is_reported_in_words() {
    let edge = EdgeRequest("https://edge.test");
    assert_eq!(
        edge.refused("exit status: 22", "full\n", " curl: (22) 503\n"),
        "the edge at https://edge.test gave no Tang key (exit status: 22): fullcurl: (22) 503"
    );
    assert_eq!(
        edge.made("thp"),
        "losos-install: the edge https://edge.test made a Tang key for this box (thp)"
    );
}
