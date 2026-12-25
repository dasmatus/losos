//! Store and Grants lifecycles against the mock rqlite node.

use super::json::Wire;
use super::mock::Mock;
use crate::signon::factor::rows::PasskeyRow;
use crate::signon::lifetime::Lifetime;
use crate::signon::oauth::device_rows::{Answer, Pending};
use crate::signon::oauth::store::Grants;
use crate::signon::oauth::token_rows::Pair;
use crate::signon::rules::Level;
use crate::signon::store::Store;

#[test]
fn store_lifecycle_over_rqlite() {
    let mock = Mock::start();
    let store = Store::rqlite(mock.access()).expect("store");
    let token = store
        .begin("eva", Level::OneFactor, false, 1000)
        .expect("begin");
    assert_eq!(
        *store
            .find(&token, 1001)
            .expect("find")
            .expect("live")
            .name(),
        "eva"
    );
    store.end(&token).expect("end");
    assert!(store.find(&token, 1002).expect("find").is_none());
    let _one = store
        .begin("eva", Level::OneFactor, false, 1000)
        .expect("begin");
    let _two = store
        .begin("eva", Level::OneFactor, true, 1000)
        .expect("begin");
    assert_eq!(store.end_person("eva").expect("end person"), 2);
    let expired = store
        .begin("oma", Level::OneFactor, false, 0)
        .expect("begin");
    assert!(store
        .find(&expired, Lifetime::idle(false) - 1)
        .expect("find")
        .is_some());
    assert!(store
        .find(&expired, 3 * Lifetime::idle(false))
        .expect("find")
        .is_none());
    let _old = store
        .begin("oma", Level::OneFactor, false, 0)
        .expect("begin");
    assert_eq!(store.sweep(Lifetime::absolute(false)).expect("sweep"), 1);
    store
        .rows(|rows| {
            rows.put_app("eva", b"sealed", 10, 100)?;
            assert_eq!(rows.app("eva")?.map(|app| app.used_step()), Some(Some(10)));
            assert!(!rows.use_step("eva", 10)?);
            assert!(rows.use_step("eva", 11)?);
            let key = PasskeyRow::build()
                .id(vec![1, 2, 3])
                .name("eva".into())
                .label("laptop".into())
                .cose(vec![9])
                .sign_count(0)
                .created(5)
                .used(None)
                .done();
            rows.add_passkey(&key)?;
            assert!(rows.add_passkey(&key).is_err());
            assert_eq!(rows.passkeys("eva")?.len(), 1);
            rows.touch_passkey(key.id(), 4, 6)?;
            let kept = rows.passkey(key.id())?.expect("kept");
            assert_eq!((kept.sign_count(), kept.used()), (4, Some(6)));
            assert_eq!(
                rows.handle_or("eva", b"first")?,
                rows.handle_or("eva", b"second")?
            );
            let summary = rows.summary("eva")?;
            assert!(summary.app());
            assert_eq!(*summary.passkeys(), vec!["laptop".to_string()]);
            assert!(rows.remove_passkey("eva", key.id())?);
            rows.remove_all("eva")?;
            assert!(!rows.any("eva")?);
            assert_eq!(rows.handle("eva")?, None);
            Ok(())
        })
        .expect("rows");
}

#[test]
fn grants_lifecycle_over_rqlite() {
    let mock = Mock::start();
    let grants = Grants::rqlite(mock.access()).expect("grants");
    let pending = Pending::build()
        .digest("code-digest".into())
        .user_code("ABCD-EFGH".into())
        .client("losos-tui".into())
        .scope("openid offline_access".into())
        .host("box.local".into())
        .expires(1000)
        .interval(5)
        .polled(None)
        .answer(Answer::Waiting)
        .name(None)
        .level(Level::OneFactor)
        .done();
    grants.put_device(&pending).expect("put device");
    let kept = grants.device("code-digest").expect("device").expect("kept");
    assert_eq!(
        (kept.user_code().as_str(), kept.answer()),
        ("ABCD-EFGH", &Answer::Waiting)
    );
    assert!(grants
        .answer(
            "ABCD-EFGH",
            Answer::Approved,
            ("eva", Level::TwoFactor),
            100
        )
        .expect("answer"));
    let pair = |access: &str, refresh: &str| {
        Pair::build()
            .grant_id("grant-1".into())
            .client("losos-tui".into())
            .name("eva".into())
            .level(Level::TwoFactor)
            .scope("openid offline_access".into())
            .host("box.local".into())
            .issued(100)
            .access((access.into(), 200))
            .refresh(Some((refresh.into(), 500)))
            .done()
    };
    assert!(grants
        .issue(&pair("access-1", "refresh-1"), None)
        .expect("issue"));
    assert!(!grants
        .token("refresh-1")
        .expect("token")
        .expect("refresh")
        .used());
    assert!(grants
        .issue(&pair("access-2", "refresh-2"), Some("refresh-1"))
        .expect("rotate"));
    assert!(grants
        .token("refresh-1")
        .expect("token")
        .expect("refresh")
        .used());
    assert!(grants.token("access-1").expect("token").is_none());
    assert!(grants.token("access-2").expect("token").is_some());
    assert!(!grants
        .issue(&pair("access-3", "refresh-3"), Some("refresh-1"))
        .expect("reused"));
}

#[test]
fn json_handles_rqlite_edge_cases() {
    let empty = br#"{"results":[{"types":["text"]}]}"#;
    let rows = Wire::parse_rows(empty).expect("parse");
    assert_eq!(rows, Vec::new());
    let failed = serde_json::json!({
        "results": [{ "error_v2": { "message": "database is locked" } }]
    });
    let body = serde_json::to_vec(&failed).expect("json");
    let error = Wire::parse_rows(&body).expect_err("error");
    assert!(error.to_string().contains("database is locked"), "{error}");
    let direct = serde_json::json!({
        "error_v2": { "message": "not the leader" }
    });
    let error = Wire::check_error(&direct).expect_err("error");
    assert!(error.to_string().contains("not the leader"), "{error}");
}

#[test]
fn a_starting_node_is_not_an_empty_one() {
    let starting = br#"{"results":[],"error":"store not open"}"#;
    assert!(Wire::parse_rows(starting).is_err());
    assert!(Wire::parse_results(starting, 1).is_err());
    assert!(Wire::parse_rows(br#"{"results":[]}"#).is_err());
    let one = br#"{"results":[{"rows_affected":1}]}"#;
    assert!(Wire::parse_results(one, 2).is_err());
    let empty = br#"{"results":[{"types":["text"],"columns":["name"]}]}"#;
    assert_eq!(Wire::parse_rows(empty).expect("no rows").len(), 0);
}
