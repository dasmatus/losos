use super::{json, web, Api, Error, Forms, Forum, Frames, HttpRequest, HttpResponse, StatusCode};

/// What one person wrote, for the card their name opens.
pub(super) struct PersonActivity;

impl PersonActivity {
    /// `GET /api/forum/people/{name}`: their newest topics, replies, channel
    /// messages and blog articles, for someone signed in.
    pub(super) async fn written(
        forum: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        if forum.person(&req).is_none() {
            return Frames::no_store(HttpResponse::build(StatusCode::UNAUTHORIZED))
                .json(json!({ "error": "sign in first" }));
        }
        let name = path.into_inner();
        let found = Forms::blocking(&forum, move |f| f.store.written_by(&name)).await;
        found.map_or_else(
            |e: Error| Api::api_error(&e),
            |items| Api::api_ok(json!({ "items": items })),
        )
    }
}
