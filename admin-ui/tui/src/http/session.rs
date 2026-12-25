//! A sign-in traded for the browser session of the `LosOS` app's window.

use serde_json::Value;

use super::{Http, HttpError};
use crate::envelope::Answer;

impl Http {
    /// The `losos_session` value the box at `url` opens for `token`, or
    /// `None` when it opens none: an older box, or a token it refuses.
    ///
    /// # Errors
    /// When the box cannot be reached or shows another certificate.
    pub fn session(&self, url: &str, token: &str) -> Result<Option<String>, HttpError> {
        let answer = self
            .agent
            .post(&format!("{url}/auth/api/oidc/session"))
            .set("Accept", "application/json")
            .set("Authorization", &format!("Bearer {token}"))
            .call();
        match answer {
            Ok(response) => Ok(response
                .all("set-cookie")
                .into_iter()
                .find_map(Http::session_value)),
            Err(ureq::Error::Status(..)) => Ok(None),
            Err(ureq::Error::Transport(_)) if self.certificate_changed() => {
                Err(HttpError::CertificateChanged)
            }
            Err(ureq::Error::Transport(cause)) => Err(HttpError::Unreachable(cause.to_string())),
        }
    }

    /// Approve the device code `code` as the person the browser `session` is
    /// signed in as; `false` while the box wants more, a second step say.
    ///
    /// # Errors
    /// When the box cannot be reached or shows another certificate.
    pub fn approve(&self, url: &str, session: &str, code: &str) -> Result<bool, HttpError> {
        let origin = url.trim_end_matches('/');
        let answer = self
            .agent
            .post(&format!("{origin}/auth/device"))
            .set("Origin", origin)
            .set("Cookie", &format!("losos_session={session}"))
            .send_form(&[("user_code", code), ("verdict", "approve")]);
        match answer {
            Ok(response) => Ok(response.status() == 200),
            Err(ureq::Error::Status(..)) => Ok(false),
            Err(ureq::Error::Transport(_)) if self.certificate_changed() => {
                Err(HttpError::CertificateChanged)
            }
            Err(ureq::Error::Transport(cause)) => Err(HttpError::Unreachable(cause.to_string())),
        }
    }

    /// Call `path` of the box at `url` as the person the browser `session`
    /// is signed in as, with `body` as JSON.
    ///
    /// # Errors
    /// When the box cannot be reached or shows another certificate.
    pub fn in_session(
        &self,
        url: &str,
        session: &str,
        (method, path): (&str, &str),
        body: &Value,
    ) -> Result<Answer, HttpError> {
        let origin = url.trim_end_matches('/');
        let request = self
            .agent
            .request(method, &format!("{origin}{path}"))
            .set("Origin", origin)
            .set("Accept", "application/json")
            .set("Content-Type", "application/json")
            .set("Cookie", &format!("losos_session={session}"));
        let text = (!body.is_null()).then(|| body.to_string());
        let answer = self.send(request, text.as_deref())?;
        Ok(Answer::build()
            .status(answer.status)
            .body(serde_json::from_str(&answer.body).unwrap_or(Value::String(answer.body)))
            .sealed(false)
            .done())
    }

    fn certificate_changed(&self) -> bool {
        *self
            .verifier
            .changed()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn session_value(header: &str) -> Option<String> {
        let value = header.strip_prefix("losos_session=")?.split(';').next()?;
        (!value.is_empty()).then(|| value.to_string())
    }
}

#[cfg(test)]
mod tests;
