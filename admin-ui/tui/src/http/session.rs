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
        Ok(Answer {
            status: answer.status,
            body: serde_json::from_str(&answer.body).unwrap_or(Value::String(answer.body)),
            sealed: false,
        })
    }

    fn certificate_changed(&self) -> bool {
        *self
            .verifier
            .changed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn session_value(header: &str) -> Option<String> {
        let value = header.strip_prefix("losos_session=")?.split(';').next()?;
        (!value.is_empty()).then(|| value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::Trust;

    #[test]
    fn a_code_is_approved_only_once_the_box_says_so() {
        let approve = |status: u16| {
            let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
            let url = format!("http://{}", server.server_addr().to_ip().unwrap());
            let box_side = std::thread::spawn(move || {
                let mut request = server.recv().unwrap();
                let mut form = String::new();
                request.as_reader().read_to_string(&mut form).unwrap();
                let shown = |name: &str| {
                    let found = request.headers().iter().find(|h| h.field.as_str() == name);
                    found.map_or_else(String::new, |h| h.value.to_string())
                };
                let seen = format!("{form} {} {}", shown("Cookie"), shown("Origin"));
                request.respond(tiny_http::Response::empty(status)).unwrap();
                seen
            });
            let http = Http::new(Trust::Public);
            let done = http.approve(&url, "abc", "TNZM-RDPZ").unwrap();
            let wanted = format!("user_code=TNZM-RDPZ&verdict=approve losos_session=abc {url}");
            assert_eq!(box_side.join().unwrap(), wanted);
            done
        };
        assert!(approve(200));
        assert!(!approve(303));
        assert!(!approve(403));
    }

    /// One request answered with `status` and `cookie`, and what it showed.
    fn ask(status: u16, cookie: &str) -> (Option<String>, String) {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.server_addr().to_ip().unwrap());
        let cookie = tiny_http::Header::from_bytes("Set-Cookie", cookie).unwrap();
        let box_side = std::thread::spawn(move || {
            let request = server.recv().unwrap();
            let shown = request
                .headers()
                .iter()
                .find(|h| h.field.equiv("Authorization"))
                .map(|h| h.value.to_string());
            let line = format!("{} {}", request.method(), request.url());
            let answer = tiny_http::Response::empty(status).with_header(cookie);
            request.respond(answer).unwrap();
            format!("{line} {}", shown.unwrap_or_default())
        });
        let session = Http::new(Trust::Public)
            .session(&url, "losos_at_x")
            .unwrap();
        (session, box_side.join().unwrap())
    }

    #[test]
    fn the_boxs_cookie_comes_back_and_a_refusal_is_none() {
        let (session, asked) = ask(200, "losos_session=abc; Path=/; Secure");
        assert_eq!(session.as_deref(), Some("abc"));
        assert_eq!(asked, "POST /auth/api/oidc/session Bearer losos_at_x");
        assert_eq!(ask(200, "theme=dark").0, None);
        assert_eq!(ask(401, "losos_session=abc").0, None);
        assert_eq!(ask(404, "losos_session=abc").0, None);
    }
}
