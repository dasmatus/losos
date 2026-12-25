//! Meters on models: routes and bodies.

use super::*;

#[test]
fn the_ai_routes_match_the_registrar() {
    let quote = Op::TapQuote {
        model: "llama-70b".to_string(),
        network: Some("base".to_string()),
        spend_per_hour: 500_000,
    };
    assert_eq!(
        Op::LlmModels { network: None }.route(),
        ("POST", "/market/llm/models")
    );
    assert_eq!(quote.route(), ("POST", "/market/taps"));
    assert_eq!(
        Op::TapConfirm {
            meter: meter().to_string(),
            wallet: wallet().to_string(),
        }
        .route(),
        ("POST", "/market/taps/confirm")
    );
    assert_eq!(
        Op::TapStop {
            meter: meter().to_string(),
            wallet: None
        }
        .route(),
        ("POST", "/market/taps/stop")
    );
    assert_eq!(
        Op::LlmChat(ask(meter(), &[("user", "hi")])).route(),
        ("POST", "/market/llm/chat")
    );
}

#[test]
fn ai_bodies_carry_the_credentials_in_snake_case_and_the_rest_as_the_edge_names_it() {
    let quote = Op::TapQuote {
        model: "llama-70b".to_string(),
        network: Some("solana".to_string()),
        spend_per_hour: 500_000,
    };
    let doc: Value = serde_json::from_str(&quote.body("box", "tok").unwrap()).unwrap();
    assert_eq!(
        doc,
        json!({ "appliance_id": "box", "token": "tok", "model": "llama-70b",
                "network": "solana", "spendPerHour": 500_000 })
    );
    let doc: Value =
        serde_json::from_str(&Op::LlmModels { network: None }.body("box", "tok").unwrap()).unwrap();
    assert_eq!(doc, json!({ "appliance_id": "box", "token": "tok" }));
    let doc: Value = serde_json::from_str(
        &Op::TapStop {
            meter: meter().to_string(),
            wallet: None,
        }
        .body("box", "tok")
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        doc,
        json!({ "appliance_id": "box", "token": "tok", "meter": meter() })
    );
    let doc: Value = serde_json::from_str(
        &Op::TapStop {
            meter: meter().to_string(),
            wallet: Some(wallet().to_string()),
        }
        .body("box", "tok")
        .unwrap(),
    )
    .unwrap();
    assert_eq!(doc["wallet"], wallet());

    let mut full = ask(meter(), &[("system", "Be brief."), ("user", "Hello")]);
    full.set_max_tokens(Some(64));
    full.set_temperature(Some(0.5));
    full.set_top_p(Some(0.9));
    full.set_stop(vec!["\n\n".to_string()]);
    let doc: Value = serde_json::from_str(&Op::LlmChat(full).body("box", "tok").unwrap()).unwrap();
    assert_eq!(
        doc,
        json!({ "appliance_id": "box", "token": "tok", "meter": meter(),
                "messages": [{ "role": "system", "content": "Be brief." },
                             { "role": "user", "content": "Hello" }],
                "maxTokens": 64, "temperature": 0.5, "topP": 0.9, "stop": ["\n\n"] })
    );
    // Unset settings stay unset, so the edge's defaults apply.
    let doc: Value = serde_json::from_str(
        &Op::LlmChat(ask(meter(), &[("user", "hi")]))
            .body("box", "tok")
            .unwrap(),
    )
    .unwrap();
    for key in ["maxTokens", "temperature", "topP", "stop"] {
        assert!(doc.get(key).is_none(), "{key}");
    }
}
