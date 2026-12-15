use super::*;

// ── The routes ────────────────────────────────────────────────────────────

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/forum", web::get().to(|| async { see_other("/forum/") }))
        .route("/forum/", web::get().to(index))
        .route("/forum/live.js", web::get().to(live_js))
        .route("/forum/latest", web::get().to(latest))
        .route("/forum/categories", web::post().to(add_category))
        .route("/forum/c/{slug}", web::get().to(category))
        .route("/forum/c/{slug}/topics", web::post().to(start_topic))
        .route("/forum/c/{slug}/messages", web::get().to(channel_fragment))
        .route("/forum/c/{slug}/messages", web::post().to(say))
        .route(
            "/forum/c/{slug}/posts/{post}/delete",
            web::post().to(delete_message),
        )
        .route("/forum/t/{id}", web::get().to(topic))
        .route("/forum/t/{id}/replies", web::post().to(reply))
        .route("/forum/t/{id}/moderate", web::post().to(moderate))
        .route("/forum/t/{id}/posts/{post}/edit", web::post().to(edit_post))
        .route(
            "/forum/t/{id}/posts/{post}/delete",
            web::post().to(delete_post),
        )
        .route("/blog", web::get().to(|| async { see_other("/blog/") }))
        .route("/blog/", web::get().to(blogs))
        .route("/blog/{name}", web::get().to(blog))
        .route("/blog/{name}/feed.xml", web::get().to(feed))
        .route("/blog/{name}/outbox", web::get().to(outbox))
        .route("/blog/{name}/followers", web::get().to(followers))
        .route("/blog/{name}/inbox", web::post().to(inbox))
        .route("/blog/{name}/new", web::get().to(write_page))
        .route("/blog/{name}/new", web::post().to(publish))
        .route("/blog/{name}/{slug}", web::get().to(article))
        .route("/blog/{name}/{slug}/edit", web::get().to(edit_page))
        .route("/blog/{name}/{slug}/edit", web::post().to(republish))
        .route("/blog/{name}/{slug}/delete", web::post().to(unpublish))
        .route("/blog/{name}/{slug}/comments", web::post().to(comment))
        .route("/.well-known/webfinger", web::get().to(webfinger))
        .route("/api/forum/status", web::get().to(api_status))
        .route("/api/forum/categories", web::get().to(api_categories))
        .route("/api/forum/c/{slug}", web::get().to(api_category))
        .route("/api/forum/t/{id}", web::get().to(api_topic))
        .route("/api/forum/topics", web::post().to(api_start_topic))
        .route("/api/forum/t/{id}/replies", web::post().to(api_reply))
        .route("/api/forum/comments", web::get().to(api_comments))
        .route("/api/forum/comments", web::post().to(api_comment))
        .route("/health", web::get().to(|| async { "ok" }))
        .default_service(web::to(missing));
}

pub(super) async fn live_js() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/javascript; charset=utf-8")
        .insert_header((header::CACHE_CONTROL, "public, max-age=3600"))
        .body(Script::Live.text())
}
