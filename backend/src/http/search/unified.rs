//! The one search over everything a person can read.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::tag::material::TagMaterial;
use crate::http::tag::reader::TagReader;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// The one search over everything a person can read.
pub(in crate::http) struct UnifiedSearch;

impl UnifiedSearch {
    /// `GET /api/search`: unified search: the cloud text, the git lines, the
    /// person's own mail, their rooms (the tag's cache), each hit graded by
    /// the areas.
    pub(in crate::http) async fn get_search(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/search", false, |who| {
            let (person, _) = TagReader::tag_who(who);
            let reader = TagReader::tag_reader(&api, who);
            let q = Asked::query_of(&req, "q").unwrap_or_default();
            if let Err(e) = crate::textsearch::validate_query(&q) {
                return Reply::err(StatusCode::BAD_REQUEST, &e);
            }
            let terms = crate::textsearch::Marks::terms(&q);
            let clearance = api.tag.state().clearance_of(None, &person);
            let cloud = TagMaterial::text_hits::<crate::textsearch::CloudHit>(
                "LOSOS_SEARCH_CLOUD_SOCKET",
                &terms,
                "q",
            );
            let git = TagMaterial::text_hits::<crate::textsearch::GitHit>(
                "LOSOS_SEARCH_GIT_SOCKET",
                &terms,
                "q",
            );
            let mut mail = Vec::new();
            if api.mail.open().is_some() {
                if let Some(owner) = who.person() {
                    if let Ok(boxes) = api.mail.mailboxes(owner) {
                        let want = terms.join(" ");
                        for mailbox in boxes.iter().take(crate::textsearch::MAX_HITS) {
                            if let Ok(page) = api.mail.list(owner, mailbox.id(), Some(&want), 0) {
                                for summary in page.messages() {
                                    let snippet = vec![format!(
                                        "{} — {}",
                                        summary
                                            .from()
                                            .iter()
                                            .map(|a| a.email().clone())
                                            .collect::<Vec<_>>()
                                            .join(", "),
                                        summary.preview()
                                    )];
                                    mail.push((
                                        format!("{} ({})", mailbox.name(), summary.subject()),
                                        snippet,
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            let chat = api.tag.events().find(&terms, 8);
            let hits = api.tag.search(&reader, clearance, &cloud, &git, mail, chat);
            let _ = q;
            HttpResponse::Ok().json(serde_json::json!({ "hits": hits }))
        })
        .await
    }
}
