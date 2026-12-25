//! `losos agents call`: the status first, then what the box answered.

use serde_json::{json, Value};

use crate::common::Run;
use crate::companion_wire::Bare;

struct Said {
    run: Run,
    status: String,
}

impl Said {
    /// What the command says when the box answers `body`.
    fn to(body: Value) -> Said {
        let run = Bare::new(vec![(200, body)])
            .client()
            .run(&["agents", "call", "{ whoami { name } }"], "");
        let status = run.err().lines().next().unwrap_or_default().to_string();
        Said { run, status }
    }

    fn json(&self) -> Value {
        serde_json::from_str(self.run.out()).unwrap_or_else(|e| panic!("{}: {e}", self.run.out()))
    }
}

#[test]
fn a_document_of_one_field_prints_that_field_or_its_refusal() {
    let said = Said::to(json!({ "data": { "whoami": { "name": "matus" } } }));
    assert_eq!((said.run.code(), &*said.status), (0, "200"));
    assert_eq!(said.json(), json!({ "name": "matus" }));

    let refusal = json!({ "message": "your AI tools only read",
        "extensions": { "status": 403, "agents": true } });
    for data in [Value::Null, json!({ "whoami": null })] {
        let said = Said::to(json!({ "data": data, "errors": [refusal] }));
        assert_eq!((said.run.code(), &*said.status), (1, "403"));
        assert_eq!(said.json()["error"], "your AI tools only read");
    }
}

#[test]
fn every_field_is_printed_and_so_is_every_error() {
    let both = json!({ "whoami": { "name": "matus" }, "boxState": { "mode": "local" } });
    let said = Said::to(json!({ "data": both }));
    assert_eq!((said.run.code(), &*said.status), (0, "200"));
    assert_eq!(said.json(), both);

    // Data that came with an error is still data.
    let some = json!({ "whoami": { "name": "matus" }, "boxState": null });
    let said = Said::to(json!({ "data": some, "errors": [{ "message": "not yours",
        "locations": [{ "line": 1, "column": 9 }], "extensions": { "status": 403 } }] }));
    assert_eq!((said.run.code(), &*said.status), (1, "403"));
    assert_eq!(said.json(), some);
    assert!(
        said.run.err().contains("1:9: not yours"),
        "{}",
        said.run.err()
    );

    let said = Said::to(json!({ "data": null, "errors": [
        { "message": "first wrong" }, { "message": "second wrong" }] }));
    assert_eq!((said.run.code(), &*said.status), (1, "400"));
    for wrong in ["first wrong", "second wrong"] {
        assert!(said.run.err().contains(wrong), "{}", said.run.err());
    }
}

#[test]
fn a_dash_reads_the_document_from_stdin() {
    let bare = Bare::new(vec![(200, json!({ "data": { "whoami": {} } }))]);
    let run = bare
        .client()
        .run(&["agents", "call", "-"], "{ whoami { role } }\n");
    assert_eq!(run.code(), 0, "{}", *run.err());
    assert_eq!(bare.documents(), ["{ whoami { role } }"]);
}
