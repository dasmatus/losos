use super::*;

fn lenders(list: &[(&str, u16, u64)]) -> Vec<(String, u16, u64)> {
    list.iter()
        .map(|(a, b, c)| ((*a).to_string(), *b, *c))
        .collect()
}

#[test]
fn groups_take_the_largest_boxes_until_the_model_fits() {
    let l = lenders(&[
        ("a", 1, 4096),
        ("b", 2, 16384),
        ("c", 3, 8192),
        ("d", 4, 8192),
    ]);
    let got = pick(24_000, &l, &BTreeSet::new(), |_| true, |p| Some(p + 100)).unwrap();
    let ids: Vec<&str> = got.iter().map(|m| m.tenant.as_str()).collect();
    assert_eq!(ids, ["b", "c"]);
    assert_eq!(got[0].port, 102);
    assert!(pick(40_000, &l, &BTreeSet::new(), |_| true, Some).is_none());
}

#[test]
fn groups_skip_taken_ineligible_and_portless_boxes() {
    let l = lenders(&[("a", 1, 8192), ("b", 2, 8192), ("c", 3, 8192)]);
    let taken: BTreeSet<String> = ["a".to_string()].into();
    let got = pick(8192, &l, &taken, |id| id != "b", Some).unwrap();
    assert_eq!(got[0].tenant, "c");
    assert!(pick(8192, &l, &taken, |id| id != "c", |p| (p != 2).then_some(p)).is_none());
}

#[test]
fn a_group_has_at_most_sixteen_boxes() {
    let many: Vec<(String, u16, u64)> = (0..40u16).map(|n| (format!("b{n:02}"), n, 1)).collect();
    assert!(pick(17, &many, &BTreeSet::new(), |_| true, Some).is_none());
    assert_eq!(
        pick(16, &many, &BTreeSet::new(), |_| true, Some)
            .unwrap()
            .len(),
        16
    );
}

#[test]
fn the_head_is_told_every_box_and_its_share() {
    let spec = HeadSpec {
        model_file: "/nix/store/x-model.gguf".into(),
        ports: vec![23001, 23007],
        split: vec![8192, 24576],
        context: 4096,
    };
    assert_eq!(
        spec.env(),
        "LLM_MODEL=/nix/store/x-model.gguf\nLLM_RPC=127.0.0.1:23001,127.0.0.1:23007\nLLM_SPLIT=8192,24576\nLLM_CTX=4096\n"
    );
}

#[test]
fn the_catalogue_is_checked() {
    let good = br#"[{"id":"llama-3-70b","name":"Llama","file":"/m.gguf","needMiB":45000,"context":8192,"priceIn":300000,"priceOut":900000,"licence":"Llama 3"}]"#;
    let got = parse_models(good).unwrap();
    assert_eq!(got[0].need_mib, 45000);
    assert!(parse_models(br#"[{"id":"Bad id","name":"","file":"","needMiB":1,"context":1,"priceIn":1,"priceOut":1,"licence":""}]"#).is_err());
    let twice = br#"[{"id":"a","name":"","file":"","needMiB":1,"context":1,"priceIn":1,"priceOut":1,"licence":""},{"id":"a","name":"","file":"","needMiB":1,"context":1,"priceIn":1,"priceOut":1,"licence":""}]"#;
    assert!(parse_models(twice).is_err());
    let free = br#"[{"id":"a","name":"","file":"","needMiB":1,"context":1,"priceIn":0,"priceOut":1,"licence":""}]"#;
    assert!(parse_models(free).is_err());
}

#[test]
fn only_known_fields_reach_the_head() {
    let req = json!({
        "messages": [{"role": "user", "content": "hi", "name": "x"}],
        "maxTokens": 10,
        "temperature": 0.5,
        "grammar": "root ::= .*",
        "n_probs": 50,
        "stream": true,
        "cache_prompt": true,
    });
    let body = chat_body(&chat_ask(&req, 4096).unwrap());
    let keys: BTreeSet<&str> = body
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "max_tokens",
            "messages",
            "n_predict",
            "stream",
            "temperature"
        ]
        .into()
    );
    assert_eq!(body["stream"], false);
    assert_eq!(body["messages"], json!([{"role": "user", "content": "hi"}]));
}

#[test]
fn a_request_is_refused_when_it_is_malformed() {
    let ok = |v: Value| chat_ask(&v, 4096).is_ok();
    assert!(!ok(json!({})));
    assert!(!ok(json!({"messages": []})));
    assert!(!ok(json!({"messages": [{"role": "tool", "content": "x"}]})));
    assert!(!ok(
        json!({"messages": [{"role": "user", "content": ["x"]}]})
    ));
    let m = json!([{"role": "user", "content": "x"}]);
    assert!(!ok(json!({"messages": m, "maxTokens": 0})));
    assert!(!ok(json!({"messages": m, "maxTokens": 5000})));
    assert!(!ok(json!({"messages": m, "maxTokens": -1})));
    assert!(!ok(json!({"messages": m, "temperature": 9})));
    assert!(!ok(
        json!({"messages": m, "stop": ["a", "b", "c", "d", "e"]})
    ));
    let long = "x".repeat(MAX_PROMPT_BYTES + 1);
    assert!(!ok(
        json!({"messages": [{"role": "user", "content": long}]})
    ));
    assert!(ok(json!({"messages": m, "stop": "\n"})));
}

#[test]
fn http_answers_are_read_to_their_length() {
    let r = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}junk";
    assert_eq!(parse_http(r).unwrap(), (200, b"{}".to_vec()));
    assert!(parse_http(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\n{}").is_err());
    assert!(parse_http(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n{}").is_err());
    assert!(parse_http(b"garbage").is_err());
}
