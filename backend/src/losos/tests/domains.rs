use super::*;

// ── Custom domains ──────────────────────────────────────────────────

#[test]
fn the_domains_view_comes_from_the_edge_and_says_available() {
    let mut f = FakeLosos::new();
    f.market_routes_mut().insert(
        "POST /domains/list".to_string(),
        (
            200,
            r#"{"eligible":true,"target":"3f9a1c0e7b2d4a55.boxes.losos.cfd","domains":[]}"#
                .to_string(),
        ),
    );
    let out = cmd_domains(&mut f).unwrap();
    assert_eq!(out["available"], true);
    assert_eq!(out["target"], "3f9a1c0e7b2d4a55.boxes.losos.cfd");
    assert_eq!(*f.public_names(), Some(Vec::new()));
    // An edge with no zone, or one that is not official yet, is a 503
    // there and "not available" here.
    f.market_routes_mut()
        .insert("POST /domains/list".to_string(), (503, String::new()));
    assert_eq!(
        cmd_domains(&mut f).unwrap(),
        serde_json::json!({ "available": false })
    );
    // An edge that did not answer leaves the last answer in place: the
    // names stop reaching the box when the edge stops routing them.
    assert_eq!(*f.public_names(), Some(Vec::new()));
}

#[test]
fn only_live_domains_reach_the_files_app_and_never_a_non_name() {
    let mut f = FakeLosos::new();
    f.market_routes_mut().insert(
        "POST /domains/list".to_string(),
        (
            200,
            r#"{"eligible":true,"domains":[
                    {"domain":"Cloud.Example.org","status":"live"},
                    {"domain":"cloud.example.org","status":"live"},
                    {"domain":"git.example.org","status":"waiting"},
                    {"domain":"a.example.org","status":"live"},
                    {"domain":"evil'];phpinfo();//","status":"live"},
                    {"status":"live"}
                ]}"#
            .to_string(),
        ),
    );
    cmd_domains(&mut f).unwrap();
    assert_eq!(
        *f.public_names(),
        Some(vec![
            "a.example.org".to_string(),
            "cloud.example.org".to_string()
        ])
    );
    // An add answers with the whole view, which is recorded the same way.
    f.market_routes_mut().insert(
        "POST /domains/add".to_string(),
        (201, r#"{"eligible":true,"domains":[]}"#.to_string()),
    );
    cmd_domain_op(
        &mut f,
        &crate::market::Op::DomainAdd {
            domain: "new.example.org".to_string(),
        },
    )
    .unwrap();
    assert_eq!(*f.public_names(), Some(Vec::new()));
}

#[test]
fn the_relay_pass_goes_to_its_file_and_never_to_the_page() {
    let pass = format!("v1.494712.{}", "ab".repeat(32));
    let mut f = FakeLosos::new();
    f.market_routes_mut().insert(
        "POST /domains/list".to_string(),
        (
            200,
            format!(r#"{{"eligible":true,"domains":[],"relay_pass":"{pass}"}}"#),
        ),
    );
    let view = cmd_domains(&mut f).unwrap();
    assert!(view.get("relay_pass").is_none(), "{view}");
    assert_eq!(f.relay_passes().last(), Some(&Some(pass)));
    // An edge without a route table sends none, and the file goes.
    f.market_routes_mut().insert(
        "POST /domains/list".to_string(),
        (200, r#"{"eligible":true,"domains":[]}"#.to_string()),
    );
    cmd_domains(&mut f).unwrap();
    assert_eq!(f.relay_passes().last(), Some(&None));
    // Nothing that is not a pass is written.
    f.market_routes_mut().insert(
        "POST /domains/list".to_string(),
        (
            200,
            r#"{"eligible":true,"domains":[],"relay_pass":"v1.1.x\nrm -rf"}"#.to_string(),
        ),
    );
    cmd_domains(&mut f).unwrap();
    assert_eq!(f.relay_passes().last(), Some(&None));
}

#[test]
fn only_an_official_edge_is_asked_about_domains() {
    use crate::market::Op;
    let mut f = FakeLosos::new().with_company_edge();
    assert_eq!(
        cmd_domains(&mut f).unwrap(),
        serde_json::json!({ "available": false, "reason": "noOfficialEdge" })
    );
    let err = cmd_domain_op(
        &mut f,
        &Op::DomainAdd {
            domain: "cloud.example.org".to_string(),
        },
    )
    .unwrap_err();
    assert!(err
        .downcast_ref::<crate::edge::OfficialEdgeRequired>()
        .is_some());
    assert!(f.market_ops().is_empty(), "{:?}", f.market_ops());
}

#[test]
fn adding_a_domain_passes_the_edges_refusal_through_in_its_words() {
    use crate::market::{Op, Refused};
    let mut f = FakeLosos::new();
    f.market_routes_mut().insert(
        "POST /domains/add".to_string(),
        (
            409,
            "a custom domain needs a payout address on the Market pane first".to_string(),
        ),
    );
    let add = Op::DomainAdd {
        domain: "cloud.example.org".to_string(),
    };
    let e = cmd_domain_op(&mut f, &add).unwrap_err();
    let r = e.downcast_ref::<Refused>().unwrap();
    assert_eq!(r.status(), 409);
    assert!(r.message().contains("payout address"));
    // A bad name never leaves the box, and a non-domain op is refused.
    let mut f = FakeLosos::new();
    let e = cmd_domain_op(
        &mut f,
        &Op::DomainAdd {
            domain: "not a name".to_string(),
        },
    )
    .unwrap_err();
    assert_eq!(e.downcast_ref::<Refused>().unwrap().status(), 400);
    assert!(cmd_domain_op(&mut f, &Op::Account).is_err());
    assert_eq!(*f.market_ops(), [] as [crate::market::Op; 0]);
}
