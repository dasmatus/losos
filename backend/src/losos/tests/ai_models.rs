use super::*;

#[test]
fn the_ai_models_are_a_quiet_view_when_the_edge_runs_none() {
    // No registrar configured, or an edge that runs no models.
    let mut f = FakeLosos::new();
    assert_eq!(
        cmd_llm_models(&mut f, None).unwrap(),
        serde_json::json!({ "available": false })
    );
    f.market_routes_mut().insert(
        "POST /market/llm/models".to_string(),
        (503, "market not configured on this edge".to_string()),
    );
    assert_eq!(
        cmd_llm_models(&mut f, None).unwrap(),
        serde_json::json!({ "available": false })
    );
    // Through an edge the root never vouched for, the registrar is not
    // even asked.
    let mut f = FakeLosos::new().with_company_edge();
    assert_eq!(
        cmd_llm_models(&mut f, None).unwrap(),
        serde_json::json!({ "available": false, "reason": "noOfficialEdge" })
    );
    assert_eq!(*f.market_ops(), [] as [crate::market::Op; 0]);
}

#[test]
fn the_ai_models_carry_the_edges_answer_and_a_loading_model_is_a_refusal() {
    use crate::market::{ChatAsk, Op, Refused};
    let mut f = FakeLosos::new();
    f.market_routes_mut().insert(
        "POST /market/llm/models".to_string(),
        (
            200,
            r#"{"network":"base","models":[{"id":"llama-70b","needMib":45000}]}"#.to_string(),
        ),
    );
    let out = cmd_llm_models(&mut f, Some("base".to_string())).unwrap();
    assert_eq!(out["available"], true);
    assert_eq!(out["models"][0]["needMib"], 45000);
    assert_eq!(
        *f.market_ops(),
        vec![Op::LlmModels {
            network: Some("base".to_string())
        }]
    );
    assert!(cmd_llm_models(&mut f, Some("../x".to_string()))
        .unwrap_err()
        .downcast_ref::<Refused>()
        .is_some());

    f.market_routes_mut().insert(
        "POST /market/llm/chat".to_string(),
        (503, "the model is still loading on its boxes".to_string()),
    );
    let chat = Op::LlmChat(
        ChatAsk::build()
            .meter("mtr_00ff".to_string())
            .messages(vec![("user".to_string(), "hi".to_string())])
            .max_tokens(None)
            .temperature(None)
            .top_p(None)
            .stop(Vec::new())
            .done(),
    );
    let err = cmd_market_op(&mut f, &chat).unwrap_err();
    let r = err.downcast_ref::<Refused>().expect("a refusal");
    assert_eq!(r.status(), 503);
    f.market_routes_mut().insert(
        "POST /market/llm/chat".to_string(),
        (
            200,
            r#"{"content":"Hello.","tokensIn":3,"tokensOut":2,"costE6":"91000"}"#.to_string(),
        ),
    );
    let out = cmd_market_op(&mut f, &chat).unwrap();
    assert_eq!(out["content"], "Hello.");
    assert_eq!(out["available"], true);
}

#[test]
fn a_box_without_a_market_is_unavailable_not_failed() {
    // No registrar configured.
    let mut f = FakeLosos::new();
    assert_eq!(
        cmd_market(&mut f).unwrap(),
        serde_json::json!({ "available": false })
    );
    // The edge runs a market but this box was not cleared for it.
    let mut f = market_fake();
    f.market_routes_mut()
        .insert("POST /market/account".to_string(), (403, String::new()));
    assert_eq!(
        cmd_market(&mut f).unwrap(),
        serde_json::json!({ "available": false })
    );
}

#[test]
fn a_company_edge_gets_sharing_but_never_the_market() {
    use crate::market::Op;
    // The same market fixture, reached through an edge the root never
    // vouched for: the view says why, the action is refused.
    let mut f = market_fake().with_company_edge();
    assert_eq!(
        cmd_market(&mut f).unwrap(),
        serde_json::json!({ "available": false, "reason": "noOfficialEdge" })
    );
    let err = cmd_market_op(
        &mut f,
        &Op::Order {
            listing_id: "lst_1".to_string(),
            quantity: 1,
        },
    )
    .unwrap_err();
    assert!(err
        .downcast_ref::<crate::edge::OfficialEdgeRequired>()
        .is_some());
    assert!(
        f.market_ops().is_empty(),
        "nothing went to the edge: {:?}",
        f.market_ops()
    );
    // Sharing through that edge is still allowed.
    assert!(crate::edge::Gate::sharing(
        &crate::model::Settings::default(),
        &crate::model::Settings::default().with_sharing_my_storage(true.into()),
        f.edge()
    )
    .is_ok());
}
