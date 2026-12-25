use super::{json, StatusCode};
use super::{
    web, Caller, Forms, Forum, Frames, Header, HttpRequest, HttpResponse, Requests, Route,
    SignInName,
};
use losos_graph::{Allowance, Answer, Asked, BadSchema, Call, Carried, Carrier, Refused, Schema};
use std::sync::Arc;

/// The Forum's and the blogs' GraphQL API, `/api/forum/graphql`.
pub struct Graph;

/// The most a visitor's request may be, in bytes. Someone signed in may
/// send a whole article.
enum Most {
    Visitor = 16 * 1024,
}

impl Graph {
    /// The schema of the `.graphql` files in `forum/graph/`.
    /// # Errors
    /// When they make no schema.
    pub fn schema() -> Result<Schema, BadSchema> {
        Schema::parse(concat!(
            include_str!("../graph/forum.graphql"),
            include_str!("../graph/blog.graphql"),
        ))
    }

    /// A GET answers queries only, so a link can change nothing.
    pub(super) async fn read(forum: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
        let pairs = url::form_urlencoded::parse(req.query_string().as_bytes()).into_owned();
        match Asked::from_pairs(pairs).and_then(Asked::read_only) {
            Ok(asked) => Graph::run(forum, &req, asked).await,
            Err(why) => Graph::refused(why),
        }
    }

    /// A POST is JSON, which no form of another site can send.
    pub(super) async fn ask(
        forum: web::Data<Forum>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let named = SignInName::is_ok(Requests::header(&req, Header::User.name()));
        if body.len() > Most::Visitor as usize && !named {
            return Graph::refuse(StatusCode::UNAUTHORIZED, "sign in to send this much");
        }
        let kind = Some(Requests::header(&req, "content-type"));
        match Asked::from_post(kind, &body) {
            Ok(asked) => Graph::run(forum, &req, asked).await,
            Err(why) => Graph::refused(why),
        }
    }

    async fn run(forum: web::Data<Forum>, req: &HttpRequest, asked: Asked) -> HttpResponse {
        let caller = Arc::new(Caller {
            who: forum.person(req),
            cross_site: Forms::cross_site(req),
        });
        let allowed = if caller.who.is_some() {
            Allowance::known()
        } else {
            Allowance::anyone()
        };
        let schema = forum.graph.clone();
        let carrier = Box::new(Inside { forum, caller });
        let answer = schema.run_within(allowed, asked, carrier).await;
        Frames::no_store(HttpResponse::Ok()).json(answer)
    }

    fn refused(why: Refused) -> HttpResponse {
        let status = StatusCode::from_u16(why.status()).unwrap_or(StatusCode::BAD_REQUEST);
        Graph::refuse(status, &why.to_string())
    }

    fn refuse(status: StatusCode, why: &str) -> HttpResponse {
        Frames::no_store(HttpResponse::build(status))
            .json(json!({ "errors": [{ "message": why }] }))
    }
}

/// Answers a field's route from the Forum itself, on a thread that may wait.
struct Inside {
    forum: web::Data<Forum>,
    caller: Arc<Caller>,
}

impl Carrier for Inside {
    fn carry(&self, call: Call) -> Carried {
        let (forum, caller) = (self.forum.clone(), Arc::clone(&self.caller));
        let work = web::block(move || Route::answer(&forum, &caller, &call));
        Box::pin(async move {
            work.await.unwrap_or_else(|e| Answer {
                status: 500,
                body: json!({ "error": e.to_string() }),
            })
        })
    }
}
