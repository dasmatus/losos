//! Text inside files, for the palette.

// `crate::textsearch` holds the searches; they run in their own units as the
// apps' own users (modules/search.nix), and lososd only relays. HTTP-only:
// the palette is the only caller. Not offered (the socket variable unset: the
// search is off, or the box runs no LosOS Repos) is 200 with
// `available: false` and the reason, never 404, which the palette latches;
// neither is a search unit that is not up yet. A bad `q` is 400 with the
// reason.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;
use std::path::Path;

/// Text inside files, for the palette.
pub(in crate::http) struct TextSearch;

impl TextSearch {
    /// `GET /api/cloud/text?q=`: files in LosOS Cloud whose text matches.
    pub(in crate::http) async fn get_cloud_text(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/cloud/text", false, |who| {
            Self::graded_text::<crate::textsearch::CloudHit>(
                &api,
                who,
                &req,
                "cloud",
                "LOSOS_SEARCH_CLOUD_SOCKET",
                "off",
            )
        })
        .await
    }

    /// `GET /api/repos/text?q=`: lines on the repositories' default branches
    /// that match.
    pub(in crate::http) async fn get_git_text(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/repos/text", false, |who| {
            Self::graded_text::<crate::textsearch::GitHit>(
                &api,
                who,
                &req,
                "git",
                "LOSOS_SEARCH_GIT_SOCKET",
                "noGit",
            )
        })
        .await
    }

    /// What the box grades, per hit: `cloud` grades the path; `git` grades
    /// the `owner/repo`, and the hit's own line lands inside like every
    /// [`crate::tag::SearchHit`].
    fn graded_area(
        state: &crate::tag::State,
        kind: &str,
        path: &str,
        repo: Option<&str>,
    ) -> Option<crate::tag::Area> {
        match kind {
            "git" => repo.and_then(|owned| state.area_of("git", owned)).cloned(),
            _ => state.area_of(kind, path).cloned(),
        }
    }

    /// [`Self::text_answer`], with the box's confidentiality grades applied for the
    /// companion in someone's AI tools: the companion reads at the clearance
    /// the person set for themselves ([`State::clearance_of`]), so an area
    /// above it never comes back.
    // The shape of the answer keeps its `available`/`partial`/`hits` exactly as
    // the palette and the MCP read them. The spare key and a person's own calls keep the lot: the
    // companion is the caller a person shares the box with.
    fn graded_text<T: serde::de::DeserializeOwned + serde::Serialize>(
        api: &Api,
        who: &Principal,
        req: &HttpRequest,
        kind: &str,
        socket_var: &str,
        off: &str,
    ) -> HttpResponse {
        let answer = match Self::text_answer::<T>(req, socket_var, off) {
            Ok(value) => value,
            Err(refused) => return *refused,
        };
        let person = match who {
            Principal::Companion(p) => p.name().clone(),
            _ => return HttpResponse::Ok().json(answer),
        };
        let state = api.tag.state();
        let clearance = state.clearance_of(None, &person);
        let mut answer = answer;
        if let Some(hits) = answer
            .get_mut("hits")
            .and_then(serde_json::Value::as_array_mut)
        {
            hits.retain(|raw| {
                let path = raw
                    .get("path")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("");
                let repo = raw.get("owner").map(|owner| {
                    format!(
                        "{}/{}",
                        owner.as_str().unwrap_or(""),
                        raw.get("repo")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("")
                    )
                });
                let area = Self::graded_area(&state, kind, path, repo.as_deref());
                crate::tag::State::allowed(clearance, area.as_ref())
            });
        }
        HttpResponse::Ok().json(answer)
    }

    /// How long lososd waits for a search before it calls it failed. The Git
    /// search answers with what it has after four seconds.
    pub(in crate::http) fn text_search_timeout() -> std::time::Duration {
        std::time::Duration::from_secs(6)
    }

    /// The one relaying, decoded: the answer's own JSON to build from, or the
    /// refusal to hand over as its own status. Only the socket's `available`
    /// frame differs from a bare relay.
    fn text_answer<T: serde::de::DeserializeOwned + serde::Serialize>(
        req: &HttpRequest,
        socket_var: &str,
        off: &str,
    ) -> Result<serde_json::Value, Box<HttpResponse>> {
        let params =
            web::Query::<std::collections::HashMap<String, String>>::from_query(req.query_string())
                .map_or_default(web::Query::into_inner);
        let q = match crate::textsearch::validate_query(params.get("q").map_or("", String::as_str))
        {
            Ok(q) => q,
            Err(e) => return Err(Box::new(Reply::err(StatusCode::BAD_REQUEST, &e))),
        };
        let limit = params
            .get("limit")
            .and_then(|l| l.parse::<usize>().ok())
            .unwrap_or(8)
            .clamp(1, crate::textsearch::MAX_HITS);
        let Some(socket) = std::env::var_os(socket_var) else {
            return Ok(serde_json::json!({ "available": false, "reason": off }));
        };
        match crate::textsearch::ask::<T>(
            Path::new(&socket),
            &q,
            limit,
            Self::text_search_timeout(),
        ) {
            Ok(answer) => Ok(serde_json::json!({
                "available": true,
                "partial": answer.partial(),
                "hits": answer.hits(),
            })),
            Err(crate::textsearch::AskError::NotUp(_)) => {
                Ok(serde_json::json!({ "available": false, "reason": "notUp" }))
            }
            Err(crate::textsearch::AskError::Failed(e)) => {
                tracing::warn!(error = %e, "text search failed");
                Err(Box::new(Reply::err(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "search failed; see the lososd journal",
                )))
            }
        }
    }
}
