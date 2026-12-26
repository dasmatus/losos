//! The files and repositories the sidebar's picker offers.

// The pins themselves are the pins plugin's (`plugins/pins/`).

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};

/// The files and repositories the sidebar's picker offers.
pub(in crate::http) struct PinLists;

impl PinLists {
    /// `GET /api/cloud/files?path=/...`: one folder of LosOS Cloud, or with
    /// `q=...` the files and folders anywhere whose name holds the text. The
    /// pin picker reads it; so can anything else on the page that looks files up.
    pub(in crate::http) async fn get_cloud_files(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/cloud/files", false, || {
            let q = Asked::query_map(&req);
            let path = q.get("path").cloned().unwrap_or_else(|| "/".to_string());
            Reply::run(&api, |b| {
                crate::pins::cmd_cloud_files(b, &path, q.get("q").map(String::as_str))
            })
        })
        .await
    }

    /// `GET /api/repos/repos[?q=...]`: the owner's repositories on LosOS Repos.
    pub(in crate::http) async fn get_git_repos(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/repos/repos", false, || {
            let q = Asked::query_map(&req);
            Reply::run(&api, |b| {
                crate::pins::cmd_git_repos(b, q.get("q").map(String::as_str))
            })
        })
        .await
    }
}
