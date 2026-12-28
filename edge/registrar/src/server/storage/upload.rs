//! Reading what a buyer's box sends to the backup door.

use std::time::Duration;

use axum::body::Body;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use futures_util::StreamExt as _;
use tokio::time::timeout;

/// A request's body. The door carries few at a time, so one that trickles in
/// may not hold a place that other boxes' backups wait for.
pub(super) struct Upload;

/// Why a body was not read to its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Cut {
    TooLarge,
    /// Nothing came for half a minute, or not all of it in a quarter hour.
    TooSlow,
    Broken,
}

impl Upload {
    /// How long the next piece may take.
    fn piece() -> Duration {
        Duration::from_secs(30)
    }

    /// How long the whole may take: a full 64 MiB at 600 kbit/s.
    fn whole() -> Duration {
        Duration::from_mins(15)
    }

    /// The body in one piece, of at most `most` bytes.
    pub(super) async fn read(body: Body, most: usize) -> Result<Vec<u8>, Cut> {
        let all = timeout(Self::whole(), Self::pieces(body, most)).await;
        all.unwrap_or(Err(Cut::TooSlow))
    }

    async fn pieces(body: Body, most: usize) -> Result<Vec<u8>, Cut> {
        let mut pieces = body.into_data_stream();
        let mut whole = Vec::new();
        loop {
            let next = timeout(Self::piece(), pieces.next()).await;
            let Some(piece) = next.map_err(|_| Cut::TooSlow)? else {
                return Ok(whole);
            };
            let piece = piece.map_err(|_| Cut::Broken)?;
            if whole.len() + piece.len() > most {
                return Err(Cut::TooLarge);
            }
            whole.extend_from_slice(&piece);
        }
    }
}

impl IntoResponse for Cut {
    fn into_response(self) -> Response {
        let (status, why) = match self {
            Self::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "a pack larger than 64 MiB"),
            Self::TooSlow => (StatusCode::REQUEST_TIMEOUT, "the pack came too slowly"),
            Self::Broken => (StatusCode::BAD_REQUEST, "the pack broke off"),
        };
        (status, why).into_response()
    }
}

#[cfg(test)]
mod tests;
