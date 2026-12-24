//! A call on the mock's routes, straight or through its GraphQL API.

use serde_json::{json, Value};

use super::Door;

impl Door {
    /// What lososd lets the companion do: read, but not the settings.
    fn companion_may(method: &str, path: &str) -> bool {
        method.eq_ignore_ascii_case("GET") && !path.starts_with("/api/settings")
    }

    /// The handler's answer, through the box's GraphQL API when it is asked;
    /// what is written down is the call of the route itself. A caller `held`
    /// to what the companion may do is refused by the route, not the API.
    pub(super) fn routed(&self, method: &str, path: &str, body: Value, held: bool) -> (u16, Value) {
        let handler = self.handler.clone();
        let refused = move |method: &str, path: &str| held && !Self::companion_may(method, path);
        let route = move |method: &str, path: &str, body: &Value| {
            if refused(method, path) {
                let why = json!({ "error": "your AI tools only read", "agents": true });
                return (403, why);
            }
            handler(method, path, body)
        };
        let graph = if self.edge {
            None
        } else {
            let asked = (method, path, &body);
            self.graph.answer(asked, route.clone())
        };
        let (status, answer, mut made) = graph.unwrap_or_else(|| {
            let (status, answer) = route(method, path, &body);
            (status, answer, vec![(method.into(), path.into(), body)])
        });
        made.retain(|(method, path, _)| !refused(method, path));
        self.calls.lock().unwrap().extend(made);
        (status, answer)
    }
}
