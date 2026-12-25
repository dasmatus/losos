//! A mock box's GraphQL API: lososd's own schema over the mock's routes,
//! so a question that a real box would refuse is refused here too.

use std::future::Future;
use std::pin::pin;
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll, Waker};

use losos_graph::{Answer, Asked, Call, Carried, Carrier, Payload, Schema};
use serde_json::{json, Value};

/// The calls the fields made: method, path, body.
pub(crate) type Calls = Vec<(String, String, Value)>;

/// Answers each field from a route table and writes the call down.
struct Table<R> {
    route: R,
    calls: Arc<Mutex<Calls>>,
}

impl<R: Fn(&str, &str, &Value) -> (u16, Value) + Send + Sync> Carrier for Table<R> {
    fn carry(&self, call: Call) -> Carried {
        let sent = match call.payload() {
            Payload::None => Value::Null,
            Payload::Json(body) => body.clone(),
            Payload::Text(text) => Value::String(text.clone()),
        };
        let (status, body) = (self.route)(call.method(), call.target(), &sent);
        let made = (call.method().clone(), call.target().clone(), sent);
        self.calls.lock().unwrap().push(made);
        Box::pin(std::future::ready(Answer::new(status, body)))
    }
}

/// The mock's `/api/graphql`, its schema parsed when first asked.
#[derive(Default)]
pub(crate) struct Graph(OnceLock<Schema>);

impl Graph {
    fn schema(&self) -> &Schema {
        self.0.get_or_init(|| {
            let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../backend/graphql");
            let files = std::fs::read_dir(folder)
                .unwrap()
                .map(|e| e.unwrap().path());
            let schemas = files.filter(|path| path.extension().is_some_and(|e| e == "graphql"));
            let text: Vec<_> = schemas
                .map(|path| std::fs::read_to_string(path).unwrap())
                .collect();
            Schema::parse(&text.join("\n")).unwrap()
        })
    }

    /// What `/api/graphql` answers, with the calls its fields made on
    /// `route`; nothing for another path.
    pub(crate) fn answer(
        &self,
        (method, path, body): (&str, &str, &Value),
        route: impl Fn(&str, &str, &Value) -> (u16, Value) + Send + Sync + 'static,
    ) -> Option<(u16, Value, Calls)> {
        let (base, query) = path.split_once('?').unwrap_or((path, ""));
        if base != "/api/graphql" {
            return None;
        }
        let asked = if method.eq_ignore_ascii_case("GET") {
            let pairs = url::form_urlencoded::parse(query.as_bytes()).into_owned();
            Asked::from_pairs(pairs).and_then(Asked::read_only)
        } else {
            Asked::from_post(Some("application/json"), body.to_string().as_bytes())
        };
        let asked = match asked {
            Ok(asked) => asked,
            Err(refused) => {
                let refusal = json!({ "errors": [{ "message": refused.to_string() }] });
                return Some((400, refusal, Vec::new()));
            }
        };
        let calls = Arc::new(Mutex::new(Vec::new()));
        let table = Table {
            route,
            calls: calls.clone(),
        };
        // Every route answers at once, so the first look finds it done.
        let mut running = pin!(self.schema().run(asked, Box::new(table)));
        let Poll::Ready(response) = running
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        else {
            panic!("a mock's route waited");
        };
        let made = std::mem::take(&mut *calls.lock().unwrap());
        Some((200, serde_json::to_value(response).unwrap(), made))
    }
}
