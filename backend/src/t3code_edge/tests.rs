use super::T3Edge;
use losos_ci_core::edge::Answer;
use serde_json::{json, Value};

/// What the page gets when the edge answers `code` with `body`.
fn page(code: u16, body: &Value) -> Value {
    let body = body.to_string().into_bytes();
    serde_json::to_value(T3Edge::read(&Ok(Answer::new(code, body)))).unwrap()
}

fn without(reason: &str) -> Value {
    json!({
        "enabled": true, "hosted": false, "reason": reason,
        "state": null, "code": null, "url": null, "sessions": 0,
    })
}

fn said(state: &str, code: &Value) -> Value {
    json!({
        "hosted": true, "state": state, "code": code,
        "box": { "load": 42, "loadAgeSeconds": 3, "sessions": 2 },
    })
}

#[test]
fn a_code_comes_with_t3s_own_address() {
    assert_eq!(
        page(200, &said("waiting", &json!("BGBW-THGW"))),
        json!({
            "enabled": true, "hosted": true, "reason": null, "state": "waiting",
            "code": "BGBW-THGW", "sessions": 2,
            "url": "https://accounts.t3.codes/device?user_code=BGBW-THGW",
        })
    );
}

#[test]
fn a_code_of_another_shape_or_after_the_sign_in_is_dropped() {
    let odd = ["BGBW-THG", "bgbw-thgw", "BGBW-THGW&next=x", "BGBWTHGW", ""];
    for code in odd {
        let page = page(200, &said("waiting", &json!(code)));
        assert_eq!((&page["code"], &page["url"]), (&Value::Null, &Value::Null));
    }
    let states = [
        ("starting", "starting"),
        ("connected", "ready"),
        ("failed", "failed"),
    ];
    for (state, shown) in states {
        let page = page(200, &said(state, &json!("BGBW-THGW")));
        assert_eq!(
            (&page["state"], &page["code"]),
            (&json!(shown), &json!(null))
        );
    }
}

#[test]
fn a_state_nobody_knows_reads_as_starting() {
    for state in ["", "cancelled", "<b>"] {
        assert_eq!(page(200, &said(state, &json!(null)))["state"], "starting");
    }
}

#[test]
fn an_edge_that_does_not_list_the_box_is_told_apart_from_one_that_is_away() {
    assert_eq!(page(404, &json!(null)), without("notHosted"));
    assert_eq!(page(401, &json!({ "error": "no" })), without("noAnswer"));
    assert_eq!(page(502, &json!(null)), without("noAnswer"));
    assert_eq!(page(200, &json!("fine")), without("noAnswer"));
    let away = T3Edge::read(&Err(anyhow::anyhow!("timed out")));
    assert_eq!(serde_json::to_value(away).unwrap(), without("noAnswer"));
}

#[test]
fn with_the_option_off_there_is_nothing_to_say() {
    let off = serde_json::to_value(T3Edge::default()).unwrap();
    assert_eq!(
        (&off["enabled"], &off["reason"]),
        (&json!(false), &json!(null))
    );
}
