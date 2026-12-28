//! How a registrar's answers read.

use super::*;

#[test]
fn the_ai_refusals_reach_the_owner_with_their_status() {
    let chat = Op::LlmChat(ask(meter(), &[("user", "hi")]));
    let refused = |op: &Op, status, body: &str| {
        let e = op.classify(status, body).unwrap_err();
        let r = e.downcast_ref::<Refused>().expect("a refusal").clone();
        (r.status(), r.message().clone())
    };
    assert_eq!(
        refused(&chat, 402, "the balance cannot cover this request"),
        (402, "the balance cannot cover this request".to_string())
    );
    assert_eq!(
        refused(&chat, 429, "a request is already running on this meter"),
        (
            429,
            "a request is already running on this meter".to_string()
        )
    );
    // A model loading is "not yet", not "no market here".
    assert_eq!(
        refused(&chat, 503, "the model is still loading on its boxes"),
        (503, "the model is still loading on its boxes".to_string())
    );
    assert_eq!(refused(&chat, 409, "this meter is not open").0, 409);
    // An edge with no models, or no market, is still unavailable.
    let models = Op::LlmModels { network: None };
    assert_eq!(
        models
            .classify(503, "market not configured on this edge")
            .unwrap(),
        Outcome::Unavailable
    );
    assert_eq!(models.classify(403, "").unwrap(), Outcome::Unavailable);
    // The other routes keep reading a 503 as no market.
    assert_eq!(
        Op::Account
            .classify(503, "the model is still loading")
            .unwrap(),
        Outcome::Unavailable
    );
}

#[test]
fn a_market_that_is_off_or_not_for_this_box_is_unavailable_not_an_error() {
    assert_eq!(
        Outcome::classify(503, "market not configured").unwrap(),
        Outcome::Unavailable
    );
    assert_eq!(Outcome::classify(403, "").unwrap(), Outcome::Unavailable);
}

#[test]
fn success_parses_json_and_tolerates_an_empty_body() {
    assert_eq!(
        Outcome::classify(200, r#"{"a":1}"#).unwrap(),
        Outcome::Reply(json!({ "a": 1 }))
    );
    assert_eq!(
        Outcome::classify(204, "").unwrap(),
        Outcome::Reply(json!({}))
    );
    assert!(Outcome::classify(200, "<html>").is_err());
}

#[test]
fn owner_actionable_refusals_keep_the_registrars_words_and_never_become_404() {
    let e = Outcome::classify(409, "not enough units available").unwrap_err();
    let r = e.downcast_ref::<Refused>().expect("a refusal");
    assert_eq!(
        (r.status(), r.message().as_str()),
        (409, "not enough units available")
    );
    let e = Outcome::classify(404, "no such listing or order").unwrap_err();
    assert_eq!(e.downcast_ref::<Refused>().unwrap().status(), 400);
    let e = Outcome::classify(400, "x\u{7}y").unwrap_err();
    assert_eq!(
        *e.downcast_ref::<Refused>().unwrap().message(),
        "the market refused the request"
    );
}

#[test]
fn faults_are_not_refusals() {
    for status in [401, 500, 502] {
        let e = Outcome::classify(status, "boom").unwrap_err();
        assert!(e.downcast_ref::<Refused>().is_none(), "{status}");
    }
}
