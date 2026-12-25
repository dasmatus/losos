//! `losos graph`: a document sent as it was typed, what it prints, and what
//! a refusal comes to.

use crate::common::{mock, owner, Client, Mock, TOKEN};
use serde_json::{json, Value};

/// A box with a sign-in, and what it answers for a few routes.
struct Desk {
    host: Mock,
    client: Client,
}

impl Desk {
    fn new() -> Desk {
        let host = mock(
            false,
            owner().key().armored_public(),
            Box::new(|method, path, body| match (method, path) {
                ("GET", "/api/me") => (200, json!({ "name": "matus", "role": "owner" })),
                ("POST", "/api/apply") => (202, json!({ "job": body })),
                _ => (403, json!({ "error": "not yours to read" })),
            }),
        );
        let client = Client::new();
        assert_eq!(client.run(&["login", host.url()], "").code(), 0);
        host.calls().lock().unwrap().clear();
        Desk { host, client }
    }

    fn json(text: &str) -> Value {
        serde_json::from_str(text).unwrap_or_else(|error| panic!("{text}: {error}"))
    }
}

#[test]
fn every_field_of_the_document_is_printed() {
    let desk = Desk::new();
    let document = "{ whoami { name } me: whoami { role } }";
    let run = desk.client.run(&["graph", document], "");
    assert_eq!(run.code(), 0, "{}", *run.err());
    let wanted = json!({ "whoami": { "name": "matus" }, "me": { "role": "owner" } });
    assert_eq!(Desk::json(run.out()), wanted);
    assert!(run.out().contains("\n  \"whoami\""), "{}", run.out());
    assert_eq!(desk.host.calls().lock().unwrap().len(), 2);
}

#[test]
fn a_mutation_takes_its_variables_and_stdin_its_document() {
    let desk = Desk::new();
    let document = "mutation($text: String!) { settingsApply(text: $text) { job } }\n";
    let run = desk
        .client
        .run(&["graph", "-", r#"{ "text": "{ }" }"#], document);
    assert_eq!(run.code(), 0, "{}", *run.err());
    let wanted = json!({ "settingsApply": { "job": "{ }" } });
    assert_eq!(Desk::json(run.out()), wanted);

    for typed in ["{oops", "[1]", "null"] {
        let run = desk.client.run(&["graph", "-", typed], document);
        assert_eq!(run.code(), 1);
        assert!(run.err().contains("not a JSON object"), "{}", run.err());
    }
    assert_eq!(desk.host.calls().lock().unwrap().len(), 1);
}

#[test]
fn a_refused_document_exits_with_what_was_wrong() {
    let desk = Desk::new();
    for document in ["{ whoami { shoeSize } }", "{ whoami", ""] {
        let run = desk.client.run(&["graph", document], "");
        assert_eq!(run.code(), 1, "{document}");
        assert_eq!(*run.out(), "", "{document}");
        assert!(!run.err().trim().is_empty(), "{document}");
    }
    let run = desk
        .client
        .run(&["graph", "{ whoami { shoeSize } }", "--json"], "");
    assert!(run.out().contains("shoeSize"), "{}", run.out());
    assert!(desk.host.calls().lock().unwrap().is_empty());

    // The route's own refusal, at the field it belongs to.
    let run = desk.client.run(&["graph", "{ boxState { mode } }"], "");
    assert_eq!(run.code(), 1);
    assert!(
        run.err().contains("1:3: not yours to read"),
        "{}",
        run.err()
    );
}

#[test]
fn an_edge_is_not_asked() {
    let me = owner();
    let edge = mock(
        true,
        me.key().armored_public(),
        Box::new(|_, _, _| (200, Value::Null)),
    );
    let mut client = Client::new();
    let file = me.file().path().to_str().unwrap();
    client.run(&["key", "import", file], "");
    let shown = edge.fingerprint();
    let run = client.run(&["login", edge.url(), "--fingerprint", &shown], TOKEN);
    assert_eq!(run.code(), 0, "{}", *run.err());
    edge.calls().lock().unwrap().clear();

    let asked = ["graph", "{ boxState { mode } }", "--host", edge.url()];
    let run = client.run(&asked, "");
    assert_eq!(run.code(), 1);
    assert!(run.err().contains("is an edge"), "{}", run.err());

    // A CI runner has an edge and no keychain.
    client.set("LOSOS_CI", "1");
    client.set("LOSOS_EDGE_URL", edge.url());
    let run = client.run(&asked[..2], "");
    assert_eq!(run.code(), 1);
    assert!(run.err().contains("is an edge"), "{}", run.err());
    assert!(edge.calls().lock().unwrap().is_empty());
}
