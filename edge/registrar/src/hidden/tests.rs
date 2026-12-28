use super::*;

/// A name of each network, right in length and letters.
enum Address {
    Onion,
    Garlic,
}

impl Address {
    fn text(&self) -> &'static str {
        match self {
            Self::Onion => "abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuvwx.onion",
            Self::Garlic => "abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrst.b32.i2p",
        }
    }
}

fn opts() -> HiddenOpts {
    HiddenOpts {
        dir: "/var/lib/losos-registrar/hidden".into(),
        addresses_file: "/var/lib/losos-hidden/addresses.json".into(),
        http_port: 8480,
        https_port: 8444,
    }
}

#[test]
fn names_are_checked_by_shape() {
    let onion = Address::Onion.text();
    let b32 = Address::Garlic.text();
    assert!(valid_onion(onion));
    assert!(valid_b32(b32));
    assert!(!valid_onion("example.com"));
    assert!(!valid_onion(&onion.to_uppercase()));
    assert!(!valid_onion(&format!("x{onion}")));
    assert!(!valid_b32(&onion.replace(".onion", ".b32.i2p")));
    assert!(!valid_b32("evil.i2p"));
    // A subdomain of an onion would route a second name to the box.
    assert!(!valid_onion(&format!("www.{onion}")));
}

#[test]
fn services_are_sorted_and_unique() {
    let text = services_json(&["b", "a", "b"], &opts());
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        v,
        serde_json::json!([
            { "id": "a", "http": 8480, "https": 8444 },
            { "id": "b", "http": 8480, "https": 8444 },
        ])
    );
    assert_eq!(services_json(&[], &opts()), "[]\n");
}

#[test]
fn addresses_drop_what_does_not_look_right() {
    let onion = Address::Onion.text();
    let b32 = Address::Garlic.text();
    let text = format!(
        r#"{{
              "box-a": {{ "tor": "{onion}", "i2p": "{b32}" }},
              "box-b": {{ "tor": "Host(`evil`)", "i2p": null }},
              "box-c": {{ "i2p": "{b32}" }},
              "box-d": {{}}
            }}"#
    );
    let parsed = parse_addresses(&text);
    assert_eq!(parsed.len(), 2);
    assert_eq!(
        parsed["box-a"].hosts(),
        vec![onion.to_string(), b32.to_string()]
    );
    assert_eq!(parsed["box-c"].tor, None);
    assert_eq!(parsed["box-c"].i2p.as_deref(), Some(b32));
    assert!(parse_addresses("not json").is_empty());
}

#[test]
fn routes_listen_on_the_hidden_entry_points_only() {
    let onion = Address::Onion.text();
    let b32 = Address::Garlic.text();
    let hidden = crate::config::Hidden::hidden_routes(&[
        crate::config::HiddenRoute::build()
            .id("box-a".into())
            .tunnel_port(50001)
            .hosts(vec![b32.into(), onion.into()])
            .done(),
        crate::config::HiddenRoute::build()
            .id("box-b".into())
            .tunnel_port(50002)
            .hosts(vec![])
            .done(),
    ]);
    let doc = hidden.document().unwrap();
    let v: serde_json::Value = serde_json::from_str(&doc).unwrap();
    let routers = v["http"]["routers"].as_object().unwrap();
    assert_eq!(routers.len(), 2, "{doc}");
    let plain = &routers["box-a-hidden"];
    assert_eq!(plain["entryPoints"], serde_json::json!([PLAIN_ENTRY_POINT]));
    assert_eq!(plain["rule"], format!("Host(`{b32}`) || Host(`{onion}`)"));
    assert!(plain.get("tls").is_none());
    let tls = &routers["box-a-hidden-tls"];
    assert_eq!(tls["entryPoints"], serde_json::json!([TLS_ENTRY_POINT]));
    // Traefik's own certificate: no resolver, no domains to ask for.
    assert_eq!(tls["tls"], serde_json::json!({}));
    assert_eq!(
        v["http"]["services"]["box-a-hidden"]["loadBalancer"]["servers"][0]["url"],
        "http://127.0.0.1:50001"
    );
    assert!(crate::config::Hidden::hidden_routes(&[]).is_empty());
}

#[test]
fn a_heartbeat_answer_keeps_only_good_names() {
    use crate::announce::hidden_from_answer;
    let onion = Address::Onion.text();
    let body = format!(r#"{{"hidden":{{"tor":"{onion}","i2p":"bad"}}}}"#);
    assert_eq!(
        hidden_from_answer(Some(&body)).as_deref(),
        Some(format!("{{\"tor\":\"{onion}\"}}\n").as_str())
    );
    assert_eq!(
        hidden_from_answer(Some(r#"{"hidden":{"tor":"x.onion"}}"#)),
        None
    );
    assert_eq!(hidden_from_answer(Some("")), None);
    assert_eq!(hidden_from_answer(None), None);
}
