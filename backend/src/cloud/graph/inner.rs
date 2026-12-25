//! The service's own routes, called without leaving the process. Every
//! check a route makes is made again for each field, on the headers the
//! caller sent.

use actix_http::Request;
use actix_service::{boxed, IntoServiceFactory, ServiceFactory};
use actix_web::body::{self, BoxBody};
use actix_web::dev::{AppConfig, Service, ServiceResponse};
use actix_web::http::header::{self, HeaderMap, HeaderName, HeaderValue};
use actix_web::http::{Method, Uri};
use actix_web::{web, App, HttpRequest};
use losos_graph::{Answer, Call, Payload};
use serde_json::{json, Value};
use std::rc::Rc;
use tokio::sync::OnceCell;

type Routes = boxed::BoxService<Request, ServiceResponse<BoxBody>, actix_web::Error>;

/// One worker's copy of the routes, made at the first request.
pub(super) struct Inner {
    configure: Box<dyn Fn(&mut web::ServiceConfig)>,
    routes: OnceCell<Routes>,
}

/// Who asked, as the headers of every call made for them.
#[derive(Clone)]
pub(super) struct Caller {
    headers: HeaderMap,
    peer: Option<std::net::SocketAddr>,
}

impl Caller {
    /// Only what says who asked and at which address: a body's length, a
    /// range or a condition would be about the GraphQL request.
    pub(super) fn of(req: &HttpRequest) -> Caller {
        let about = |name: &HeaderName| {
            matches!(name.as_str(), "authorization" | "host" | "user-agent")
                || name.as_str().starts_with("x-losos-cloud-")
                || name.as_str().starts_with("x-forwarded-")
        };
        let mut headers = HeaderMap::new();
        for (name, value) in req.headers().iter().filter(|(name, _)| about(name)) {
            headers.append(name.clone(), value.clone());
        }
        Caller {
            headers,
            peer: req.peer_addr(),
        }
    }

    /// `input` without what is null. A field left out and one that is null
    /// are the same to GraphQL, and the routes read only the first.
    fn given(input: Value) -> Value {
        match input {
            Value::Object(entries) => {
                let given = entries.into_iter().filter(|(_, value)| !value.is_null());
                given
                    .map(|(name, value)| (name, Caller::given(value)))
                    .collect()
            }
            Value::Array(items) => items.into_iter().map(Caller::given).collect(),
            other => other,
        }
    }

    /// The request `call` is, or `None` when it spells no address.
    fn request(self, call: Call) -> Option<Request> {
        let (kind, sent) = match call.payload {
            Payload::None => (None, Vec::new()),
            Payload::Json(input) => {
                let input = Caller::given(input).to_string();
                (Some("application/json"), input.into_bytes())
            }
            Payload::Text(text) => (Some("text/plain; charset=utf-8"), text.into_bytes()),
        };
        let mut request = Request::with_payload(actix_http::Payload::from(sent));
        let head = request.head_mut();
        head.method = Method::from_bytes(call.method.as_bytes()).ok()?;
        head.uri = call.target.parse::<Uri>().ok()?;
        head.peer_addr = self.peer;
        head.headers = self.headers;
        if let Some(kind) = kind {
            let kind = HeaderValue::from_static(kind);
            head.headers.insert(header::CONTENT_TYPE, kind);
        }
        Some(request)
    }
}

impl Inner {
    pub(super) fn new(configure: impl Fn(&mut web::ServiceConfig) + 'static) -> Rc<Inner> {
        Rc::new(Inner {
            configure: Box::new(configure),
            routes: OnceCell::new(),
        })
    }

    /// What the route `call` names answers `caller`.
    pub(super) async fn answer(&self, call: Call, caller: Caller) -> Answer {
        let Some(request) = caller.request(call) else {
            return Inner::failed(400, "badRequest", "an argument does not fit in the route");
        };
        let routes = self.routes.get_or_try_init(|| async {
            let app = App::new().configure(&self.configure);
            let made = app.into_factory().new_service(AppConfig::default()).await;
            made.map(boxed::service)
        });
        let answered = match routes.await {
            Ok(routes) => routes.call(request).await,
            Err(()) => return Inner::failed(500, "internal", "the routes did not start"),
        };
        let response = match answered {
            Ok(response) => response.into_parts().1,
            Err(refused) => refused.error_response(),
        };
        let status = response.status().as_u16();
        let kind = response.headers().get(header::CONTENT_TYPE);
        let text = kind.is_some_and(|kind| kind.as_bytes().starts_with(b"text/"));
        match body::to_bytes(response.into_body()).await {
            Ok(bytes) => Answer {
                status,
                body: Inner::read(status, text, &bytes),
            },
            Err(_) => Inner::failed(500, "internal", "the answer broke off"),
        }
    }

    /// A text stays one, whatever it holds. Any other answer that went well
    /// and says nothing is `true`, for the fields that only do something.
    fn read(status: u16, text: bool, bytes: &[u8]) -> Value {
        if text {
            return json!(String::from_utf8_lossy(bytes));
        }
        if bytes.is_empty() {
            return json!((200..300).contains(&status));
        }
        serde_json::from_slice(bytes)
            .unwrap_or_else(|_| json!(String::from_utf8_lossy(bytes).into_owned()))
    }

    fn failed(status: u16, code: &str, message: &str) -> Answer {
        Answer {
            status,
            body: json!({ "error": message, "code": code }),
        }
    }
}
