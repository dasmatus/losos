//! `<prefix>/graphql`, and the wall around the routes behind it.

use super::courier::Courier;
use super::inner::{Caller, Inner};
use super::Door;
use crate::cloud::api::error;
use crate::cloud::server::cross_site;
use crate::graph::body::Body;
use actix_web::http::{header, Method, StatusCode};
use actix_web::{guard, web, HttpRequest, HttpResponse};
use losos_graph::{Allowance, Asked, Refused};
use std::rc::Rc;

/// Who asks, as far as the endpoint cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asker {
    Known,
    /// A reader nobody signed in, where the API has something for them.
    Anyone,
}

impl Asker {
    /// The largest request. A signed-in person's holds a whole document.
    fn body(self) -> usize {
        match self {
            Asker::Known => 16 << 20,
            Asker::Anyone => 64 << 10,
        }
    }

    /// Routes one request may call.
    fn calls(self) -> usize {
        match self {
            Asker::Known => 32,
            Asker::Anyone => 4,
        }
    }

    /// How much one request may ask for, and how much may come back.
    fn allowance(self) -> Allowance {
        match self {
            Asker::Known => Allowance::known(),
            Asker::Anyone => Allowance::anyone(),
        }
    }
}

/// Tells who asks, or refuses them before anything is read.
type Checks = fn(&HttpRequest) -> Result<Asker, Box<HttpResponse>>;

pub(crate) struct Endpoint {
    door: Door,
    checks: Checks,
    inner: Rc<Inner>,
}

impl Endpoint {
    /// Mounts `door`'s endpoint and shuts what it does not let in. The
    /// routes themselves go into `cfg` after this, and `inside` puts the
    /// same ones into the copy the endpoint calls.
    pub(crate) fn mount(
        cfg: &mut web::ServiceConfig,
        door: Door,
        checks: Checks,
        inside: impl Fn(&mut web::ServiceConfig) + 'static,
    ) {
        let wall = door.clone();
        let shut = guard::fn_guard(move |asked| {
            let head = asked.head();
            !wall.lets_in(head.method.as_str(), head.uri.path())
        });
        let prefix = door.prefix();
        let endpoint = Rc::new(Endpoint {
            door,
            checks,
            inner: Inner::new(inside),
        });
        cfg.service(
            web::resource(format!("{prefix}/graphql")).to(move |req, body| {
                let endpoint = endpoint.clone();
                async move { endpoint.answer(req, body).await }
            }),
        )
        .service(
            web::scope(prefix)
                .guard(shut)
                .default_service(web::to(|| async { Endpoint::no_such_call() })),
        );
    }

    fn no_such_call() -> HttpResponse {
        error(StatusCode::NOT_FOUND, "notFound", "no such call")
    }

    async fn answer(&self, req: HttpRequest, body: web::Payload) -> HttpResponse {
        let (request, who) = match self.taken(&req, body).await {
            Ok(taken) => taken,
            Err(refused) => return *refused,
        };
        let caller = Caller::of(&req);
        let (courier, mut errands) = Courier::new(who.calls());
        let fetch = async {
            while let Some((call, reply)) = errands.recv().await {
                let (inner, caller) = (self.inner.clone(), caller.clone());
                // On its own, so a page that goes away does not stop a
                // change halfway.
                actix_web::rt::spawn(async move {
                    let _ = reply.send(inner.answer(call, caller).await);
                });
            }
            std::future::pending::<()>().await;
        };
        let schema = self.door.schema();
        let run = schema.run_within(who.allowance(), request, Box::new(courier));
        let response = tokio::select! {
            response = run => response,
            () = fetch => return Endpoint::no_such_call(),
        };
        HttpResponse::Ok()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .json(response)
    }

    /// The request, once it is one this endpoint takes from this caller.
    async fn taken(
        &self,
        req: &HttpRequest,
        body: web::Payload,
    ) -> Result<(Asked, Asker), Box<HttpResponse>> {
        let who = match (self.checks)(req) {
            Ok(who) => who,
            Err(refused) => {
                Body::new(body).discard().await;
                return Err(refused);
            }
        };
        let read = match *req.method() {
            Method::GET => {
                let pairs = url::form_urlencoded::parse(req.query_string().as_bytes());
                Asked::from_pairs(pairs.into_owned()).and_then(Asked::read_only)
            }
            Method::POST => {
                let kind = req.headers().get(header::CONTENT_TYPE);
                let kind = kind.and_then(|kind| kind.to_str().ok());
                Endpoint::posted(req, kind, body, who).await?
            }
            _ => {
                let (status, message) = (StatusCode::METHOD_NOT_ALLOWED, "send a POST or a GET");
                return Err(Box::new(error(status, "badRequest", message)));
            }
        };
        read.map(|request| (request, who)).map_err(|why| {
            let status = StatusCode::from_u16(why.status()).unwrap_or(StatusCode::BAD_REQUEST);
            Box::new(error(status, "badRequest", &why.to_string()))
        })
    }

    /// The request a POST holds. One from another site may read, as a GET
    /// may: its page cannot see the answer. It may not change anything.
    async fn posted(
        req: &HttpRequest,
        kind: Option<&str>,
        body: web::Payload,
        who: Asker,
    ) -> Result<Result<Asked, Refused>, Box<HttpResponse>> {
        let body = Body::new(body).read(who.body()).await.map_err(|unread| {
            let code = match unread.status() {
                StatusCode::PAYLOAD_TOO_LARGE => "tooLarge",
                _ => "badRequest",
            };
            Box::new(error(unread.status(), code, unread.sentence()))
        })?;
        let asked = Asked::from_post(kind, &body);
        if !cross_site(req) {
            return Ok(asked);
        }
        match asked.and_then(Asked::read_only) {
            Err(Refused::Writes) => {
                let message = "a request from another site";
                Err(Box::new(error(StatusCode::FORBIDDEN, "crossSite", message)))
            }
            read => Ok(read),
        }
    }
}
