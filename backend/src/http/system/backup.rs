//! Backups, and erasing the box.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::market::relay::MarketRelay;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::sent::Sent;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Backups, and erasing the box.
pub(in crate::http) struct BackupRoutes;

impl BackupRoutes {
    /// `GET /api/backup`: the bucket without its secret, the last backup, the
    /// job running now, and an erase under way.
    pub(in crate::http) async fn get_backup(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/backup", false, || {
            Reply::run(&api, crate::erase::cmd_backup)
        })
        .await
    }

    /// `POST /api/backup/target`: set the bucket.
    ///
    /// Raw bytes rather than actix's JSON extractor, for the reason
    /// `post_set_password` gives: the extractor's rejection would render the
    /// body, and this body carries the bucket's secret key.
    pub(in crate::http) async fn post_backup_target(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(
            &api,
            &req,
            "/api/backup/target",
            true,
            || match serde_json::from_slice::<Sent<crate::backup::TargetInput>>(&body) {
                Ok(sent) => Reply::run(&api, |b| {
                    crate::erase::cmd_backup_target(b, sent.into_value())
                }),
                Err(_) => Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"endpoint", "bucket", "prefix", "region", "accessKeyId", "secretAccessKey"}"#,
                ),
            },
        ).await
    }

    /// `POST /api/backup/target/bought`: back up to storage this box bought on
    /// the mesh, `{"order": "ord_…"}`. Relayed: the door's key is set at the
    /// edge first.
    pub(in crate::http) async fn post_backup_target_bought(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        match Asked::field_str(&doc, "order") {
            Some(order) => {
                MarketRelay::relayed(&api, &req, "/api/backup/target/bought", true, move |b| {
                    crate::erase::cmd_backup_target_bought(b, &order)
                })
                .await
            }
            None => {
                Guard::guarded(&api, &req, "/api/backup/target/bought", true, || {
                    Reply::err(
                        StatusCode::BAD_REQUEST,
                        r#"body must be JSON: {"order": "ord_…"}"#,
                    )
                })
                .await
            }
        }
    }

    /// `DELETE /api/backup/target`: forget the bucket; the backups in it stay.
    pub(in crate::http) async fn delete_backup_target(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/backup/target", true, || {
            Reply::run(&api, crate::erase::cmd_backup_target_clear)
        })
        .await
    }

    /// `POST /api/backup/run`: back up now.
    pub(in crate::http) async fn post_backup_run(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/backup/run", true, || {
            Reply::run(&api, crate::erase::cmd_backup_run)
        })
        .await
    }

    /// `POST /api/backup/restore` `{"code": "<recovery code>"}`: pull the
    /// latest backup back. Raw bytes for the same reason as the target.
    pub(in crate::http) async fn post_backup_restore(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/backup/restore", true, || {
            let code = serde_json::from_slice::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("code").and_then(|c| c.as_str()).map(str::to_string));
            match code {
                Some(code) => Reply::run(&api, |b| crate::erase::cmd_restore(b, &code)),
                None => Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"code": "<recovery code>"}"#,
                ),
            }
        })
        .await
    }

    /// `POST /api/erase` `{"backup": true|false}`: start erasing the box.
    pub(in crate::http) async fn post_erase(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/erase", true, || {
            let backup = serde_json::from_slice::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("backup").and_then(serde_json::Value::as_bool));
            match backup {
                Some(backup) => Reply::run(&api, |b| crate::erase::cmd_erase(b, backup)),
                None => Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"backup": true|false}"#,
                ),
            }
        })
        .await
    }

    /// `POST /api/erase/cancel`: stop an erase before it reaches the edge.
    pub(in crate::http) async fn post_erase_cancel(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/erase/cancel", true, || {
            Reply::run(&api, crate::erase::cmd_erase_cancel)
        })
        .await
    }
}
