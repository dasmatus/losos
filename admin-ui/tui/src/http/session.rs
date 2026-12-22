//! A sign-in traded for the browser session of the `LosOS` app's window.

use super::{Http, HttpError};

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
