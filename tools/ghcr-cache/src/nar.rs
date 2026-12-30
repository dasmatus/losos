//! Answers to requests for a NAR.

use std::{
    convert::Infallible,
    pin::Pin,
    task::{Context, Poll},
};

use actix_web::{
    body::{BodySize, MessageBody, SizedStream},
    http::header,
    web::Bytes,
    HttpResponse,
};
use ghcr_cache_core::Counter;

use crate::{
    cache::{AskAgain, Cache},
    registry::NarSource,
    server::Server,
};

/// The body a HEAD request is told the size of and never sent.
struct Withheld {
    size: u64,
}

impl MessageBody for Withheld {
    type Error = Infallible;

    fn size(&self) -> BodySize {
        BodySize::Sized(self.size)
    }

    fn poll_next(
        self: Pin<&mut Self>,
        _context: &mut Context<'_>,
    ) -> Poll<Option<Result<Bytes, Infallible>>> {
        Poll::Ready(None)
    }
}

/// One request for the NAR a narinfo named.
pub(crate) struct NarRequest<'request> {
    hash: &'request str,
    nar_name: &'request str,
    head_only: bool,
}

impl<'request> NarRequest<'request> {
    pub(crate) fn new(hash: &'request str, nar_name: &'request str, head_only: bool) -> Self {
        NarRequest {
            hash,
            nar_name,
            head_only,
        }
    }

    pub(crate) async fn answer(&self, cache: &Cache) -> HttpResponse {
        let (counter, response) = match self.found(cache).await {
            Ok(Some(response)) => (Counter::NarHit, response),
            Ok(None) => (Counter::NarMiss, Server::missing()),
            Err(AskAgain) => (Counter::NarError, Server::ask_again()),
        };
        cache.count(counter);
        response
    }

    async fn found(&self, cache: &Cache) -> Result<Option<HttpResponse>, AskAgain> {
        let Some(artifact) = cache.artifact(self.hash).await? else {
            return Ok(None);
        };
        if artifact.nar_name() != self.nar_name {
            return Ok(None);
        }
        let size = artifact.nar_size();
        if self.head_only {
            return Ok(Some(
                HttpResponse::Ok()
                    .content_type("application/x-nix-nar")
                    .body(Withheld { size }),
            ));
        }
        Ok(match cache.nar(self.hash, &artifact).await? {
            // The address is signed for a few minutes, so nobody may keep it.
            NarSource::Storage(address) => Some(
                HttpResponse::Found()
                    .insert_header((header::LOCATION, address))
                    .insert_header((header::CACHE_CONTROL, "no-store"))
                    .finish(),
            ),
            NarSource::Stream(answer) => Some(
                HttpResponse::Ok()
                    .content_type("application/x-nix-nar")
                    .body(SizedStream::new(size, answer.bytes_stream())),
            ),
            NarSource::Gone => None,
        })
    }
}
