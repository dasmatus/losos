//! What git answered.

use actix_web::web;
use tokio::io::AsyncReadExt;

/// git's stdout as a response body, and what to do once git is done.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Answer {
    stdout: tokio::process::ChildStdout,
    child: Option<tokio::process::Child>,
    after: Option<Box<dyn FnOnce() + Send>>,
}

impl Answer {
    pub(super) fn into_stream(
        self,
    ) -> impl futures_util::Stream<Item = Result<web::Bytes, std::io::Error>> {
        futures_util::stream::unfold(Some(self), |answer| async move {
            let mut answer = answer?;
            let mut buf = vec![0u8; 64 * 1024];
            match answer.stdout.read(&mut buf).await {
                Ok(0) => {
                    if let Some(mut child) = answer.child.take() {
                        match child.wait().await {
                            Ok(status) if !status.success() => {
                                tracing::warn!(%status, "git ended with an error");
                            }
                            Err(e) => tracing::warn!(error = ?e, "could not wait for git"),
                            _ => {}
                        }
                    }
                    if let Some(after) = answer.after.take() {
                        // Before the answer ends, so the pusher's next call
                        // sees it; off the worker, as it reads git and the records.
                        if let Err(e) = web::block(after).await {
                            tracing::warn!(error = ?e, "the bookkeeping of a push failed");
                        }
                    }
                    None
                }
                Ok(n) => {
                    buf.truncate(n);
                    Some((Ok(web::Bytes::from(buf)), Some(answer)))
                }
                Err(e) => Some((Err(e), None)),
            }
        })
    }
}
