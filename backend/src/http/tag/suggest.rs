//! What LosOS Tag suggests unasked.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::tag::reader::TagReader;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// What LosOS Tag suggests unasked.
pub(in crate::http) struct TagSuggest;

impl TagSuggest {
    /// `GET /api/tag/suggest?room=`: whether the tag is suggested in this
    /// room: the room's tail at hand, and the count of what looks like
    /// questions a person asked and no assistant answered.
    pub(in crate::http) async fn get_tag_suggest(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/tag/suggest", false, |who| {
            let Some(room) = Asked::query_of(&req, "room") else {
                return Reply::err(StatusCode::BAD_REQUEST, "which room?");
            };
            if !TagReader::tag_reader(&api, who).reads_room(&room) {
                return Reply::err(StatusCode::FORBIDDEN, "you are not in that room");
            }
            let tail = api.tag.events().room(&room, 20);
            let questions = tail
                .iter()
                .filter(|event| {
                    let text = event.text().trim_start();
                    text.ends_with('?')
                        || text.starts_with("how ")
                        || text.starts_with("what ")
                        || text.starts_with("where ")
                })
                .count();
            let carried = tail
                .iter()
                .any(|event| event.sender().contains(crate::tag::TagName::Prefix.text()));
            // The pill writes `@LosOS`, which only a room it is in can hear.
            let builtin = crate::tag::TagName::builtin_localpart();
            let here = api.tag.rooms().holds(&room, &builtin);
            HttpResponse::Ok().json(serde_json::json!({
                "suggest": here && !carried && questions >= 2,
                "assistant": crate::tag::TagName::BuiltinSlug.text(),
            }))
        })
        .await
    }
}
