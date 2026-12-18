//! The two halves of a smart-HTTP request body: a push to its author's own
//! branches read whole, and a body fed into git.

use super::{push_capabilities, pushed_refs, refused_push, OWN_BRANCHES_LIMIT, PREAMBLE_LIMIT};
use crate::forge::server;
use actix_web::{web, HttpResponse};
use futures_util::StreamExt;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::io::AsyncWriteExt;

/// The body of one RPC.
pub(super) struct Rpc;

impl Rpc {
    /// A push kept to its author's own branches, read whole and its
    /// commands checked before git sees any of it.
    pub(super) async fn own_branches(
        payload: &mut web::Payload,
        gzip: bool,
        prefix: &str,
    ) -> Result<Vec<u8>, Box<HttpResponse>> {
        let mut raw = Vec::new();
        while let Some(chunk) = payload.next().await {
            let Ok(chunk) = chunk else {
                return Err(Box::new(
                    HttpResponse::BadRequest().json(server::message("The push broke off.")),
                ));
            };
            raw.extend_from_slice(&chunk);
            if raw.len() > OWN_BRANCHES_LIMIT {
                return Err(Box::new(
                    HttpResponse::PayloadTooLarge().json(server::message("The push is too large.")),
                ));
            }
        }
        if gzip {
            use std::io::Read;
            let mut out = Vec::new();
            let mut d = flate2::read::GzDecoder::new(&raw[..]).take(OWN_BRANCHES_LIMIT as u64 + 1);
            if d.read_to_end(&mut out).is_err() || out.len() > OWN_BRANCHES_LIMIT {
                return Err(Box::new(
                    HttpResponse::BadRequest().json(server::message("The push is not gzip.")),
                ));
            }
            raw = out;
        }
        let refs = pushed_refs(&raw).filter(|refs| !refs.is_empty());
        let ok = refs.as_ref().is_some_and(|refs| {
            refs.iter()
                .all(|r| r.starts_with(prefix) && r.len() > prefix.len())
        });
        if !ok {
            let branch = prefix.trim_start_matches("refs/heads/");
            let reason = format!(
                "You may push only to branches under {branch} here: name yours {branch}<name>."
            );
            return Err(Box::new(match refs {
                Some(refs) => HttpResponse::Ok()
                    .content_type("application/x-git-receive-pack-result")
                    .insert_header(("Cache-Control", "no-cache"))
                    .body(refused_push(&refs, &push_capabilities(&raw), &reason)),
                None => HttpResponse::Forbidden().json(server::message(&reason)),
            }));
        }
        Ok(raw)
    }

    /// The request body into git, unzipped on the way when it came gzipped.
    pub(super) async fn feed(
        mut stdin: tokio::process::ChildStdin,
        mut payload: web::Payload,
        whole: Option<Vec<u8>>,
        gzip: bool,
        keep: Option<Arc<Mutex<Vec<u8>>>>,
    ) {
        if let Some(whole) = whole {
            if let Some(keep) = &keep {
                let mut k = keep.lock().unwrap_or_else(PoisonError::into_inner);
                k.extend_from_slice(&whole[..whole.len().min(PREAMBLE_LIMIT)]);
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
                let mut k = keep.lock().unwrap_or_else(PoisonError::into_inner);
                if k.len() < PREAMBLE_LIMIT {
                    let room = PREAMBLE_LIMIT - k.len();
                    k.extend_from_slice(&bytes[..bytes.len().min(room)]);
                }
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
