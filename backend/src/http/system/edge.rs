//! The edge in reach, and which one the box uses.

use crate::http::gate::Gate;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::losos::{cmd_edge, cmd_edge_path};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use std::future::ready;

/// The edge in reach, and which one the box uses.
pub(in crate::http) struct EdgeRoutes;

impl EdgeRoutes {
    /// What the daemon found when it last looked for an edge gateway.
    pub(in crate::http) async fn get_edge(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/edge", false, || {
            Reply::run(&api, cmd_edge)
        })
        .await
    }

    /// Live list of edge gateways: Server-Sent Events, one `edge` event whenever
    /// the scan cache or the in-flight browse flag changes. The Mesh pane
    /// follows this so a gateway appearing or vanishing does not need a reload.
    /// Falls back to polling GET /api/edge when this route is missing.
    pub(in crate::http) async fn get_edge_watch(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        if let Err(refused) = Gate::gate_at(&api, &req, "/api/edge/watch", None, false) {
            return *refused;
        }
        let backend = api.backend.clone();
        let rx = backend.subscribe_edge();
        let stream = futures_util::stream::unfold(
            (backend, rx, true),
            |(backend, mut rx, first)| async move {
                if !first {
                    tokio::select! {
                        changed = rx.changed() => {
                            if changed.is_err() {
                                return None;
                            }
                        }
                        () = tokio::time::sleep(std::time::Duration::from_secs(15)) => {
                            return Some((
                                Ok::<_, std::io::Error>(web::Bytes::from_static(b": keepalive\n\n")),
                                (backend, rx, false),
                            ));
                        }
                    }
                }
                let doc = match backend.serialized(cmd_edge) {
                    Ok(v) => v,
                    Err(e) => {
                        tracing::warn!(error = ?e, "edge watch could not read the scan");
                        return None;
                    }
                };
                let chunk = format!("event: edge\ndata: {doc}\n\n");
                Some((Ok(web::Bytes::from(chunk)), (backend, rx, false)))
            },
        );
        ready(
            HttpResponse::Ok()
                .content_type("text/event-stream")
                .insert_header(("Cache-Control", "no-cache"))
                .insert_header(("X-Accel-Buffering", "no"))
                .streaming(stream),
        )
        .await
    }

    /// The owner connects to a discovered edge gateway, or forgets that
    /// preference: `{"url": "http://office.local:8443"}` or `{"url": null}`.
    pub(in crate::http) async fn post_edge_path(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/edge/path", true, || {
            let parsed = serde_json::from_slice::<serde_json::Value>(&body).ok();
            let url = match parsed.as_ref().and_then(|v| v.get("url")) {
                Some(serde_json::Value::Null) => None,
                Some(serde_json::Value::String(u)) if crate::edge::plain_http_url(u) => {
                    Some(u.clone())
                }
                _ => {
                    return Reply::err(
                        StatusCode::BAD_REQUEST,
                        r#"body must be JSON: {"url": "<http(s) url>"|null}"#,
                    )
                }
            };
            Reply::run(&api, |l| cmd_edge_path(l, url.as_deref()))
        })
        .await
    }

    /// The owner lets the company edge in use manage LosOS Cloud, LosOS Repos and
    /// the apps, or stops it: `{"enabled": bool}`.
    pub(in crate::http) async fn post_edge_manage(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/edge/manage", true, || {
            let Some(enabled) = serde_json::from_slice::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("enabled").and_then(serde_json::Value::as_bool))
            else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"enabled": true|false}"#,
                );
            };
            let resp = Reply::run(&api, |l| crate::losos::cmd_edge_manage(l, enabled));
            api.backend.publish_managed();
            resp
        })
        .await
    }

    /// The owner moves the box to a secondary cluster in reach, or lets it settle
    /// anew: `{"cluster": "office"}` or `{"cluster": null}`.
    pub(in crate::http) async fn post_edge_cluster(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/edge/cluster", true, || {
            let parsed = serde_json::from_slice::<serde_json::Value>(&body).ok();
            let cluster = match parsed.as_ref().and_then(|v| v.get("cluster")) {
                Some(serde_json::Value::Null) => None,
                Some(serde_json::Value::String(c)) if crate::edge::cluster_name(c) => {
                    Some(c.clone())
                }
                _ => {
                    return Reply::err(
                        StatusCode::BAD_REQUEST,
                        r#"body must be JSON: {"cluster": "<name>"|null}"#,
                    )
                }
            };
            Reply::run(&api, |l| {
                crate::losos::cmd_edge_cluster(l, cluster.as_deref())
            })
        })
        .await
    }
}
