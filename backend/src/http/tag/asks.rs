//! Asking an assistant, and following the answer.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::tag::material::TagMaterial;
use crate::http::tag::reader::TagReader;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Asking an assistant, and following the answer.
pub(in crate::http) struct TagAsks;

impl TagAsks {
    /// `POST /api/tag/ask`: an ask by hand, backgrounded: what the composer's
    /// suggestion sends, and what a test sends. The body is
    /// `{ "question", "assistant"?, "skills"?, "room"? }`.
    pub(in crate::http) async fn post_tag_ask(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<serde_json::Value>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/tag/ask", true, |who| {
            let (person, _admin) = TagReader::tag_who(who);
            let reader = TagReader::tag_reader(&api, who);
            let body = body.into_inner();
            let question = body
                .get("question")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string();
            if question.trim().is_empty() {
                return Reply::err(StatusCode::BAD_REQUEST, "ask a question");
            }
            let slug = body
                .get("assistant")
                .and_then(serde_json::Value::as_str)
                .unwrap_or(crate::tag::TagName::BuiltinSlug.text());
            let state = api.tag.state();
            let assistant = state
                .assistants()
                .iter()
                .find(|a| *a.slug() == slug && a.enabled())
                .filter(|a| {
                    *a.owner() == person || *a.owner() == crate::tag::TagName::Everyone.text()
                })
                .cloned()
                .unwrap_or_else(|| state.assistants()[0].clone());
            let clearance = api.tag.state().clearance_of(Some(&assistant), &person);
            let skills = body
                .get("skills")
                .and_then(serde_json::Value::as_array)
                .map_or_default(|s| {
                    s.iter()
                        .filter_map(serde_json::Value::as_str)
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                });
            // A voice ask is a person waiting on the line, so it runs like a
            // mention (the queue's pressure gate never pauses it), and its
            // answer goes back to the call, not into a room. Its answer is read
            // aloud to everyone in the call, so the asker's files, mail and
            // rooms are not searched for it unless the page says the asker
            // allowed that for this call (`grounded`).
            let voice = body.get("voice").and_then(serde_json::Value::as_bool) == Some(true);
            let grounded = body.get("grounded").and_then(serde_json::Value::as_bool) == Some(true);
            let material = if voice && !grounded {
                None
            } else {
                TagMaterial::tag_material(&api, &reader, clearance, &question)
                    .map(|hits| serde_json::json!({ "hits": hits, "skills": skills }))
                    .map_err(|e| Reply::err(StatusCode::BAD_REQUEST, &e))
                    .ok()
            };
            let mut job = crate::tag::queue::Fresh::ask(
                &person,
                &format!("{}{}", crate::tag::TagName::Prefix.text(), assistant.slug()),
                if voice {
                    crate::tag::queue::Origin::Mention
                } else {
                    crate::tag::queue::Origin::Suggestion
                },
                &question,
            );
            job.set_material(material);
            job.set_room(
                body.get("room")
                    .and_then(serde_json::Value::as_str)
                    .filter(|_| !voice)
                    .map(str::to_string),
            );
            // The answer posts into the room and reads its recent messages:
            // only a room the asker is in.
            if job
                .room()
                .as_deref()
                .is_some_and(|room| !reader.reads_room(room))
            {
                return Reply::err(StatusCode::FORBIDDEN, "you are not in that room");
            }
            job.set_rooms(reader.rooms().iter().cloned().collect());
            // The web step is the ask's own opt-in: the composer's pill and
            // the MCP's schema send it, and the query still carries the
            // subject alone.
            match api.tag.enqueue(job) {
                Ok(job) => HttpResponse::Ok().json(serde_json::json!({
                    "id": job.id(), "state": job.state(),
                })),
                Err(e) => Reply::err(StatusCode::BAD_REQUEST, &e),
            }
        })
        .await
    }

    /// `GET /api/tag/asks/{id}`: one ask's state and the answer so far, for
    /// the caller's own, an administrator's anything. A running turn's answer
    /// grows between reads; the voice agent speaks it a sentence at a time.
    pub(in crate::http) async fn get_tag_ask(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/tag/asks/{id}", false, |who| {
            let (person, admin) = TagReader::tag_who(who);
            let id = path.into_inner();
            let state = api.tag.state();
            match state
                .jobs()
                .iter()
                .find(|j| *j.id() == id && (admin || *j.person() == person))
            {
                Some(job) => HttpResponse::Ok().json(serde_json::json!({
                    "id": job.id(), "state": job.state(),
                    "answer": job.answer(), "error": job.error(),
                })),
                None => Reply::err(StatusCode::NOT_FOUND, "no such ask"),
            }
        })
        .await
    }

    /// `DELETE /api/tag/asks/{id}`: a person's own ask, an administrator's
    /// anything.
    pub(in crate::http) async fn delete_tag_ask(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/tag/asks/{id}", true, |who| {
            let (person, admin) = TagReader::tag_who(who);
            let mine = who.person().is_some();
            match api.tag.stop(
                if mine { Some(&person) } else { None },
                admin,
                &path.into_inner(),
            ) {
                Ok(()) => HttpResponse::Ok().json(serde_json::json!({ "ok": true })),
                Err(e) => Reply::err(StatusCode::BAD_REQUEST, &e),
            }
        })
        .await
    }
}
