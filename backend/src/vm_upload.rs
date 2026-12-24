//! A disk image on its way to the edge, from the browser or LosOS Cloud. The
//! browser cannot reach the edge and the file is gigabytes, so lososd asks for
//! a single-use ticket and pipes the image into `curl --upload-file -` a chunk
//! at a time, neither buffering it nor holding its lock. The ticket never
//! reaches an argument vector or the browser.

pub(crate) mod cloud_copy;
pub(crate) mod cloud_file;
pub(crate) mod edge_pipe;

use crate::market::Refused;
use actix_web::web;
use anyhow::Context;
use edge_pipe::EdgePipe;
use futures_core::Stream;
use std::pin::Pin;

/// What the edge answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answer {
    pub(crate) status: u16,
    pub(crate) body: String,
}

impl Answer {
    /// The stored image's own words from the edge, or its refusal.
    pub(crate) fn stored(&self) -> Result<serde_json::Value, Refused> {
        let not_taken = || Refused {
            status: 502,
            message: "the edge did not take the image".to_string(),
        };
        let status = match self.status {
            200..=299 => return serde_json::from_str(&self.body).map_err(|_| not_taken()),
            408 | 409 | 413 | 415 => self.status,
            400 | 404 => 400,
            other => {
                tracing::error!(status = other, "the edge refused an image upload");
                return Err(not_taken());
            }
        };
        Err(Refused {
            status,
            message: crate::market::Refused::public_message(&self.body),
        })
    }

    /// Send the browser's upload to `<registrar_url><upload_path>`. An
    /// answer from the edge, refusals included, is an `Ok`.
    pub(crate) async fn of_upload(
        registrar_url: &str,
        upload_path: &str,
        mut payload: web::Payload,
    ) -> anyhow::Result<Self> {
        let mut pipe = EdgePipe::open(registrar_url, upload_path)?;
        while let Some(chunk) =
            std::future::poll_fn(|cx| Pin::new(&mut payload).poll_next(cx)).await
        {
            let chunk = chunk.map_err(|error| anyhow::anyhow!("the upload broke off: {error}"))?;
            // A write blocks while curl waits on the edge; it runs on actix's
            // blocking pool so the server's own thread keeps answering.
            let sent = web::block(move || {
                let sent = pipe.send(&chunk);
                (pipe, sent)
            });
            let (back, sent) = sent.await.context("sending the image on")?;
            pipe = back;
            if sent.is_err() {
                break;
            }
        }
        web::block(move || pipe.finish())
            .await
            .context("waiting for curl")?
    }
}

#[cfg(test)]
mod tests;
