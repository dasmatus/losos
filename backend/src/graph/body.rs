//! A request's body, read to its end even when it is refused. nginx is still
//! sending the rest while an early answer goes out, finds the connection
//! closed and tells the caller 502 in its place.

use std::pin::Pin;

use actix_web::http::StatusCode;
use actix_web::web::{Bytes, BytesMut, Payload};
use futures_core::Stream;

/// How much is read of a body that is too large.
enum Drain {
    /// nginx's `client_max_body_size` for `/api/graphql`
    /// (modules/api-uploads.nix).
    Bytes = 32 << 20,
}

/// Why there is no body to run.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Unread {
    TooLarge,
    BrokenOff,
}

impl Unread {
    pub(crate) fn status(&self) -> StatusCode {
        match self {
            Unread::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Unread::BrokenOff => StatusCode::BAD_REQUEST,
        }
    }

    pub(crate) fn sentence(&self) -> &'static str {
        match self {
            Unread::TooLarge => "the request is too large",
            Unread::BrokenOff => "the request ended early",
        }
    }
}

/// A body still to come.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(crate) struct Body(Payload);

impl Body {
    /// All of it, or [`Unread::TooLarge`] once it is through. No more than
    /// `most` bytes are held at a time.
    pub(crate) async fn read(mut self, most: usize) -> Result<Bytes, Unread> {
        let (mut kept, mut seen) = (BytesMut::new(), 0);
        while let Some(chunk) = self.next().await {
            let chunk = chunk?;
            seen += chunk.len();
            if seen <= most {
                kept.extend_from_slice(&chunk);
            } else {
                kept = BytesMut::new();
            }
            if seen > most.max(Drain::Bytes as usize) {
                break;
            }
        }
        if seen > most {
            return Err(Unread::TooLarge);
        }
        Ok(kept.freeze())
    }

    /// Reads it and keeps nothing, for a caller who is refused anyway.
    pub(crate) async fn discard(self) {
        let _ = self.read(0).await;
    }

    async fn next(&mut self) -> Option<Result<Bytes, Unread>> {
        let chunk = std::future::poll_fn(|cx| Pin::new(&mut self.0).poll_next(cx)).await?;
        Some(chunk.map_err(|_| Unread::BrokenOff))
    }
}
