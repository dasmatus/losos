//! One field's call as a request to its route, and the route's answer as
//! the field reads it.

use std::net::SocketAddr;

use actix_web::body::{to_bytes, MessageBody};
use actix_web::dev::ServiceResponse;
use actix_web::http::header::{self, HeaderMap, HeaderName, HeaderValue};
use actix_web::http::{Method, Uri};
use actix_web::test::TestRequest;
use actix_web::HttpRequest;
use losos_graph::{Answer, Call, Payload};
use serde_json::{json, Value};
use tokio::sync::oneshot;

/// One call on its way to its route.
pub(super) struct Errand {
    call: Call,
    asker: Asker,
    answer: oneshot::Sender<Answer>,
}

/// What the request that asked said of its caller, as it arrived.
#[derive(Clone)]
pub(super) struct Asker {
    headers: HeaderMap,
    peer: Option<SocketAddr>,
}

impl Asker {
    pub(super) fn of(req: &HttpRequest) -> Asker {
        let mut headers = HeaderMap::new();
        for (name, value) in req.headers() {
            if !Self::of_the_message(name) {
                headers.append(name.clone(), value.clone());
            }
        }
        Asker {
            headers,
            peer: req.peer_addr(),
        }
    }

    /// Whether a header is about the outer request's body or connection
    /// and says nothing of the caller.
    fn of_the_message(name: &HeaderName) -> bool {
        [
            header::CONTENT_LENGTH,
            header::CONTENT_TYPE,
            header::CONTENT_ENCODING,
            header::TRANSFER_ENCODING,
            header::ACCEPT_ENCODING,
            header::CONNECTION,
            header::EXPECT,
        ]
        .contains(name)
    }
}

impl Errand {
    pub(super) fn new(call: Call, asker: Asker, answer: oneshot::Sender<Answer>) -> Errand {
        Errand {
            call,
            asker,
            answer,
        }
    }

    /// Hands the answer to whoever asked, who may have gone.
    pub(super) fn deliver(self, answer: Answer) {
        let _ = self.answer.send(answer);
    }

    pub(super) fn request(&self) -> Option<TestRequest> {
        let uri = Uri::try_from(&self.call.target).ok()?;
        let method = Method::from_bytes(self.call.method.as_bytes()).ok()?;
        let mut request = TestRequest::default().uri(&uri.to_string()).method(method);
        for (name, value) in &self.asker.headers {
            request = request.append_header((name.clone(), value.clone()));
        }
        if let Some(peer) = self.asker.peer {
            request = request.peer_addr(peer);
        }
        let typed = |request: TestRequest, kind| {
            request.insert_header((header::CONTENT_TYPE, HeaderValue::from_static(kind)))
        };
        request = match &self.call.payload {
            Payload::None => request,
            Payload::Json(value) => {
                typed(request, "application/json").set_payload(value.to_string())
            }
            Payload::Text(text) => typed(request, "text/plain").set_payload(text.clone()),
        };
        Some(request)
    }

    /// The route's answer as a field reads it: `true` where it has no body,
    /// and a refusal's sentence under `error`, where every service has it.
    pub(super) async fn answered<Body: MessageBody>(response: ServiceResponse<Body>) -> Answer {
        let status = response.status().as_u16();
        let went_well = response.status().is_success();
        let Ok(bytes) = to_bytes(response.into_body()).await else {
            return Self::plain(500, "LosOS Repos could not answer.");
        };
        if went_well && bytes.is_empty() {
            return Answer {
                status,
                body: Value::Bool(true),
            };
        }
        match serde_json::from_slice(&bytes) {
            Ok(Value::Object(mut body)) if !went_well => {
                if let Some(sentence) = body.remove("message") {
                    body.insert("error".to_string(), sentence);
                }
                Answer {
                    status,
                    body: Value::Object(body),
                }
            }
            Ok(body) => Answer { status, body },
            Err(_) => Self::plain(status, String::from_utf8_lossy(&bytes).trim()),
        }
    }

    /// The answer of a route that was never reached.
    pub(super) fn refused(error: &actix_web::Error) -> Answer {
        let status = error.as_response_error().status_code().as_u16();
        Self::plain(status, &error.to_string())
    }

    /// A refusal that is one sentence.
    pub(super) fn plain(status: u16, sentence: &str) -> Answer {
        Answer {
            status,
            body: json!({ "error": sentence }),
        }
    }
}
