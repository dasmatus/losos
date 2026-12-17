use super::{
    json, web, BodyForm, Deserialize, Error, Forms, Forum, Frames, HttpRequest, HttpResponse,
    Person, StatusCode, Value, Views,
};

// ── JSON ──────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub(super) struct ApiTopic {
    pub(super) category: String,
    pub(super) title: String,
    pub(super) body: String,
}

/// The JSON API the admin pages and lososd call.
pub(super) struct Api;

impl Api {
    pub(super) fn api_error(e: &Error) -> HttpResponse {
        let status = match e {
            Error::Invalid(_) => StatusCode::BAD_REQUEST,
            Error::NotFound => StatusCode::NOT_FOUND,
            Error::Forbidden => StatusCode::FORBIDDEN,
            Error::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Frames::no_store(HttpResponse::build(status)).json(json!({ "error": e.to_string() }))
    }

    pub(super) fn api_ok(v: Value) -> HttpResponse {
        Frames::no_store(HttpResponse::Ok()).json(v)
    }

    /// `GET /api/forum/status`: whether people can write, and how the
    /// fediverse finds the blogs.
    pub(super) fn api_status(f: &Forum, req: &HttpRequest) -> HttpResponse {
        let gate = f.gate();
        let who = f.person(req);
        Api::api_ok(json!({
            "open": gate.open,
            "reason": gate.reason,
            "federating": f.federating().is_some(),
            "host": f.public_host(),
            "me": who.as_ref().map(|p| &p.name),
        }))
    }

    pub(super) async fn api_categories(f: web::Data<Forum>) -> HttpResponse {
        match Forms::blocking(&f, |f| f.store.categories()).await {
            Ok(c) => Api::api_ok(json!({ "categories": c })),
            Err(e) => Api::api_error(&e),
        }
    }

    pub(super) async fn api_category(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        let slug = path.into_inner();
        let page_n = Views::page_number(&req);
        match Forms::blocking(&f, move |f| {
            Ok((f.store.category(&slug)?, f.store.topics(&slug, page_n)?))
        })
        .await
        {
            Ok((c, t)) => Api::api_ok(json!({ "category": c, "topics": t })),
            Err(e) => Api::api_error(&e),
        }
    }

    pub(super) async fn api_topic(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<i64>,
    ) -> HttpResponse {
        let id = path.into_inner();
        let page_n = Views::page_number(&req);
        match Forms::blocking(&f, move |f| {
            Ok((f.store.topic(id)?, f.store.posts(id, page_n)?))
        })
        .await
        {
            Ok((t, p)) => Api::api_ok(json!({ "topic": t, "posts": p })),
            Err(e) => Api::api_error(&e),
        }
    }

    /// A JSON write: the same person and gate rules as a form.
    pub(super) fn api_writer(f: &Forum, req: &HttpRequest) -> Result<Person, Box<HttpResponse>> {
        if Forms::cross_site(req) {
            return Err(Box::new(
                Frames::no_store(HttpResponse::Forbidden()).json(json!({ "error": "crossSite" })),
            ));
        }
        let Some(who) = f.person(req) else {
            return Err(Box::new(
                Frames::no_store(HttpResponse::Unauthorized()).json(json!({ "error": "signIn" })),
            ));
        };
        let gate = f.gate();
        if !gate.open {
            return Err(Box::new(Frames::no_store(HttpResponse::Conflict()).json(
                json!({
                    "error": "the box's connection does not allow writing",
                    "reason": gate.reason,
                }),
            )));
        }
        Ok(who)
    }

    pub(super) async fn api_start_topic(
        f: web::Data<Forum>,
        req: HttpRequest,
        body: web::Json<ApiTopic>,
    ) -> HttpResponse {
        let who = match Api::api_writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let b = body.into_inner();
        match Forms::blocking(&f, move |f| {
            f.store.start_topic(&who, &b.category, &b.title, &b.body)
        })
        .await
        {
            Ok(t) => Api::api_ok(json!({ "topic": t })),
            Err(e) => Api::api_error(&e),
        }
    }

    pub(super) async fn api_reply(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<i64>,
        body: web::Json<BodyForm>,
    ) -> HttpResponse {
        let who = match Api::api_writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let id = path.into_inner();
        let text = body.into_inner().body;
        match Forms::blocking(&f, move |f| f.store.reply(&who, id, &text)).await {
            Ok(p) => Api::api_ok(json!({ "post": p })),
            Err(e) => Api::api_error(&e),
        }
    }
}
