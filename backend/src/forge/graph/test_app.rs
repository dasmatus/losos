//! LosOS Repos as its listeners serve it, for the tests of the endpoint.

use std::path::Path;

use actix_web::body::to_bytes;
use actix_web::http::header::HeaderMap;
use actix_web::http::StatusCode;
use actix_web::test::{init_service, TestRequest};
use actix_web::{dev::Service, web, App};
use serde_json::{json, Value};

use crate::forge::server::{self, Listener, State};
use crate::forge::test_box::{admin_token, state_at};

/// A box in a folder of the test's own.
#[derive(losos_fields::Fields)]
#[fields(get(state), edit(state))]
pub(super) struct TestBox {
    state: web::Data<State>,
    /// Whether requests come in on the socket only nginx opens.
    trusted: bool,
}

/// An answer as it left the listener.
#[derive(Debug, losos_fields::Fields)]
#[fields(get(headers, body), copy(status), build)]
pub(super) struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

impl TestBox {
    pub(super) fn at(dir: &Path, trusted: bool) -> TestBox {
        TestBox {
            state: web::Data::new(state_at(dir)),
            trusted,
        }
    }

    /// A box with settings of its own, behind nginx.
    pub(super) fn of(state: State) -> TestBox {
        TestBox {
            state: web::Data::new(state),
            trusted: true,
        }
    }

    /// The same box behind its other listener.
    pub(super) fn other_door(&self) -> TestBox {
        TestBox {
            state: self.state.clone(),
            trusted: !self.trusted,
        }
    }

    pub(super) async fn send(&self, request: TestRequest) -> Reply {
        let app = App::new()
            .app_data(self.state.clone())
            .app_data(web::Data::new(Listener::new(self.trusted)))
            .configure(server::routes);
        let app = init_service(app).await;
        let answer = app.call(request.to_request()).await.unwrap();
        let (status, headers) = (answer.status(), answer.headers().clone());
        let bytes = to_bytes(answer.into_body()).await.unwrap();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Reply {
            status,
            headers,
            body,
        }
    }

    pub(super) fn post(query: &str, variables: &Value) -> TestRequest {
        TestRequest::post()
            .uri("/api/graphql")
            .insert_header(("host", "box.local"))
            .set_json(json!({ "query": query, "variables": variables }))
    }

    /// `query` as the administrator acting for `person`, or for nobody.
    pub(super) async fn ask_as(&self, person: &str, query: &str, variables: Value) -> Value {
        let request = Self::post(query, &variables)
            .insert_header(("authorization", format!("token {}", admin_token())))
            .insert_header(("x-losos-as", person));
        if !person.is_empty() {
            self.state.store().ensure_user(person, "", "").unwrap();
        }
        let reply = self.send(request).await;
        assert_eq!(reply.status, StatusCode::OK, "{reply:?}");
        reply.body
    }

    /// The same, for a query that has to go well.
    pub(super) async fn data(&self, query: &str, variables: Value) -> Value {
        let mut body = self.ask_as("eva", query, variables).await;
        assert_eq!(body.get("errors"), None, "{query}: {body}");
        body["data"].take()
    }
}
