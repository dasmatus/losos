use std::sync::{Arc, Mutex};

use serde_json::json;

use super::serve_tests::server;
use super::Protocol;

#[test]
fn an_unknown_version_gets_the_newest_and_junk_gets_errors() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let connects = Arc::new(Mutex::new(0));
    let mut served = server(&asked, &connects);
    let answer = served
        .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "1999-01-01" } }))
        .unwrap();
    assert_eq!(
        answer["result"]["protocolVersion"],
        Protocol::all()[0].word()
    );
    assert_eq!(
        served.handle_line("{not json").unwrap()["error"]["code"],
        -32700
    );
    assert_eq!(
        served.handle_line(r#"{"jsonrpc":"2.0","id":3}"#).unwrap()["error"]["code"],
        -32600
    );
    assert!(served
        .handle_line(r#"{"jsonrpc":"2.0","id":3,"result":{}}"#)
        .is_none());
    let batch = served.handle_line(
        r#"[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","method":"x"}]"#,
    );
    assert_eq!(batch.unwrap().as_array().unwrap().len(), 1);
    assert_eq!(*connects.lock().unwrap(), 0, "nothing here needed the box");
}
