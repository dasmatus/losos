//! Whole files in and out over `WebDAV`, streamed, for `losos sync`.

use std::io::Read;
use std::sync::PoisonError;

use super::{Http, HttpError};

/// One `WebDAV` call of [`Http::dav`].
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Dav<'a> {
    method: &'a str,
    url: &'a str,
    /// The `Authorization` header.
    proof: &'a str,
    headers: &'a [(&'a str, &'a str)],
}

/// What a [`Dav`] call came to; the body is still to be read.
#[derive(losos_fields::Fields)]
#[fields(get, edit(etag, body), take(etag, body), build)]
pub struct Answer {
    status: u16,
    etag: Option<String>,
    body: Box<dyn Read + Send + Sync>,
}

impl Http {
    /// Make `call`, sending `size` bytes of `body` when it has one.
    ///
    /// # Errors
    /// When the box cannot be reached or shows another certificate. An
    /// answer that refuses is an answer.
    pub fn dav(
        &self,
        call: &Dav<'_>,
        body: Option<(u64, &mut dyn Read)>,
    ) -> Result<Answer, HttpError> {
        let mut request = self
            .streams
            .request(call.method, call.url)
            .set("Authorization", call.proof);
        for (name, value) in call.headers {
            request = request.set(name, value);
        }
        let result = match body {
            Some((size, body)) => request
                .set("Content-Length", &size.to_string())
                .send(body.take(size)),
            None => request.call(),
        };
        match result {
            Ok(response) | Err(ureq::Error::Status(_, response)) => Ok(Answer {
                status: response.status(),
                etag: response
                    .header("oc-etag")
                    .or_else(|| response.header("etag"))
                    .map(|etag| etag.trim_matches('"').to_string()),
                body: response.into_reader(),
            }),
            Err(ureq::Error::Transport(cause)) => {
                let changed = self.verifier.changed();
                if *changed.lock().unwrap_or_else(PoisonError::into_inner) {
                    return Err(HttpError::CertificateChanged);
                }
                Err(HttpError::Unreachable(cause.to_string()))
            }
        }
    }
}
