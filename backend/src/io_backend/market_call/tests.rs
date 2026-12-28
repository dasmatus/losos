//! The market relay against a curl that answers as an edge does.

use super::*;
use crate::edge_call::fake_curl::{Called, FakeCurl};
use crate::market::{Outcome, Refused};
use serde_json::json;

struct Asker {
    curl: FakeCurl,
}

impl Asker {
    fn asks(&self, op: &Op) -> anyhow::Result<Outcome> {
        let config = Config::build()
            .registrar_url("https://register.example".into())
            .appliance_id("mattbox".into())
            .token_file(
                self.curl
                    .holding("token", "secret-token\n")
                    .display()
                    .to_string(),
            )
            .done();
        let curl = self.curl.path();
        let call = MarketCall::new(&curl, &config, op, "cGlu");
        let (status, body) = call.run()?;
        op.classify(status, &body)
    }

    fn order() -> Op {
        Op::Confirm {
            order_id: "ord_1".into(),
            tx: "0xab".into(),
            network: None,
        }
    }
}

#[test]
fn an_anonymous_page_is_signed_over_graphql_and_not_on_the_old_route() {
    let empty = json!({ "data": { "marketListings": [] } }).to_string();
    let new = Asker {
        curl: FakeCurl::new().answers(Called::Graph, 200, &empty),
    };
    assert_eq!(new.asks(&Op::Browse).unwrap(), Outcome::Reply(json!([])));
    let given = new.curl.given(Called::Graph);
    assert_eq!(given["extensions"]["token"], "secret-token");

    let old = Asker {
        curl: FakeCurl::new()
            .answers(Called::Graph, 404, "")
            .answers(Called::Route, 200, "[]"),
    };
    assert_eq!(old.asks(&Op::Browse).unwrap(), Outcome::Reply(json!([])));
    let told = old.curl.told(Called::Route);
    assert!(told.contains("\n--request\nGET\n") && !told.contains("--data-binary"));
}

#[test]
fn a_payment_is_confirmed_once_whatever_goes_wrong() {
    let silent = Asker {
        curl: FakeCurl::new().answers(Called::Route, 204, ""),
    };
    assert!(silent.asks(&Asker::order()).is_err());
    assert_eq!(silent.curl.times(Called::Graph), 1);
    assert_eq!(silent.curl.times(Called::Route), 0);
}

#[test]
fn an_answer_reads_the_same_from_an_old_edge_and_a_new_one() {
    let done = json!({ "data": { "marketConfirm": true } }).to_string();
    let refused = |status: u16, message: &str| {
        let error = json!({ "message": message, "extensions": { "status": status } });
        json!({ "data": null, "errors": [error] }).to_string()
    };
    let new = |said: &str| Asker {
        curl: FakeCurl::new().answers(Called::Graph, 200, said),
    };
    let old = |status, said: &str| Asker {
        curl: FakeCurl::new()
            .answers(Called::Graph, 404, "")
            .answers(Called::Route, status, said),
    };
    let order = Asker::order();
    for edge in [new(&done), old(204, "")] {
        assert_eq!(edge.asks(&order).unwrap(), Outcome::Reply(json!({})));
    }
    for status in [403, 503] {
        let sentence = "market not configured on this edge";
        for edge in [new(&refused(status, sentence)), old(status, sentence)] {
            assert_eq!(edge.asks(&order).unwrap(), Outcome::Unavailable);
        }
    }
    // An AI route's 503 without a sentence is no market either.
    let models = Op::LlmModels { network: None };
    for edge in [new(&refused(503, "HTTP 503")), old(503, "")] {
        assert_eq!(edge.asks(&models).unwrap(), Outcome::Unavailable);
    }
    for (status, shown) in [(400, 400), (404, 400), (409, 409), (429, 429)] {
        for edge in [new(&refused(status, "sold out")), old(status, "sold out")] {
            let why = edge.asks(&order).unwrap_err();
            let refusal = why.downcast_ref::<Refused>().unwrap();
            assert_eq!(
                (refusal.status(), &**refusal.message()),
                (shown, "sold out")
            );
        }
    }
}
