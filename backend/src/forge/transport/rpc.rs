//! The two halves of a smart-HTTP request body: a push to its author's own
//! branches read whole, and a body fed into git.

use crate::forge::server;
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use losos_forge_core::wire::{Kept, Limit, OwnPush, Service};
use std::sync::{Arc, Mutex, PoisonError};
use tokio::io::AsyncWriteExt;

/// The body of one RPC.
pub(super) struct Rpc;

impl Rpc {
    /// The answer to a request whose content type is not the service's.
    pub(super) fn refuses(req: &HttpRequest, service: Service) -> Option<HttpResponse> {
        let expected = service.request_type();
        let content_type = req
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        (content_type != expected).then(|| {
            HttpResponse::UnsupportedMediaType()
                .json(server::message(&format!("Expected {expected}.")))
        })
    }

    /// A push kept to its author's own branches, read whole and its
    /// commands checked before git sees any of it.
    pub(super) async fn own_branches(
        payload: &mut web::Payload,
        gzip: bool,
        prefix: &str,
    ) -> Result<Vec<u8>, Box<HttpResponse>> {
        let limit = Limit::OwnBranches.bytes();
        let mut raw = Vec::new();
        while let Some(chunk) = payload.next().await {
            let Ok(chunk) = chunk else {
                return Err(Box::new(
                    HttpResponse::BadRequest().json(server::message("The push broke off.")),
                ));
            };
            raw.extend_from_slice(&chunk);
            if raw.len() > limit {
                return Err(Box::new(
                    HttpResponse::PayloadTooLarge().json(server::message("The push is too large.")),
                ));
            }
        }
        if gzip {
            use std::io::Read;
            let mut out = Vec::new();
            let mut d = flate2::read::GzDecoder::new(&raw[..]).take(limit as u64 + 1);
            if d.read_to_end(&mut out).is_err() || out.len() > limit {
                return Err(Box::new(
                    HttpResponse::BadRequest().json(server::message("The push is not gzip.")),
                ));
            }
            raw = out;
        }
        match OwnPush::judge(&raw, prefix) {
            OwnPush::Allowed => Ok(raw),
            OwnPush::Reported(report) => Err(Box::new(
                HttpResponse::Ok()
                    .content_type(Service::ReceivePack.result_type())
                    .insert_header(("Cache-Control", "no-cache"))
                    .body(report),
            )),
            OwnPush::Unread(reason) => Err(Box::new(
                HttpResponse::Forbidden().json(server::message(&reason)),
            )),
        }
    }

    /// The request body into git, unzipped on the way when it came gzipped.
    pub(super) async fn feed(
        mut stdin: tokio::process::ChildStdin,
        mut payload: web::Payload,
        whole: Option<Vec<u8>>,
        gzip: bool,
        keep: Option<Arc<Mutex<Kept>>>,
    ) {
        if let Some(whole) = whole {
            if let Some(keep) = &keep {
                keep.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .add(&whole);
            }
            let _ = stdin.write_all(&whole).await;
            let _ = stdin.shutdown().await;
            return;
        }
        let mut decoder = gzip.then(|| flate2::write::GzDecoder::new(Vec::new()));
        while let Some(chunk) = payload.next().await {
            let Ok(chunk) = chunk else { return };
            let bytes = match decoder.as_mut() {
                Some(d) => {
                    use std::io::Write;
                    if d.write_all(&chunk).is_err() {
                        return;
                    }
                    std::mem::take(d.get_mut())
                }
                None => chunk.to_vec(),
            };
            if let Some(keep) = &keep {
                keep.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .add(&bytes);
            }
            if stdin.write_all(&bytes).await.is_err() {
                return;
            }
        }
        if let Some(d) = decoder {
            if let Ok(rest) = d.finish() {
                let _ = stdin.write_all(&rest).await;
            }
        }
        let _ = stdin.shutdown().await;
    }
}
