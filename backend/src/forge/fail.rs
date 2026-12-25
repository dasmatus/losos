//! The refusals of LosOS Repos, and who is challenged for a password.

use actix_web::body::MessageBody;
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::http::{header, StatusCode};
use actix_web::middleware::Next;
use actix_web::HttpResponse;

use super::server::message;
use losos_forge_core::access::Refusal;

/// Why a request gets no answer it wanted: the status and one sentence,
/// as `{"message": "..."}`. A 401 carries the challenge git answers by
/// asking its credential helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fail {
    pub status: StatusCode,
    pub message: String,
}

impl Fail {
    pub fn new(status: StatusCode, message: impl Into<String>) -> Fail {
        Fail {
            status,
            message: message.into(),
        }
    }
    pub(crate) fn not_found(what: &str) -> Fail {
        Refusal::missing(what).into()
    }
    pub fn bad(message: impl Into<String>) -> Fail {
        Refusal::bad(message).into()
    }
    pub fn forbidden(message: impl Into<String>) -> Fail {
        Refusal::forbidden(message).into()
    }
    pub fn unauthorized(message: impl Into<String>) -> Fail {
        Refusal::sign_in(message).into()
    }
}

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.status.as_u16(), self.message)
    }
}

impl actix_web::ResponseError for Fail {
    fn status_code(&self) -> StatusCode {
        self.status
    }
    fn error_response(&self) -> HttpResponse {
        let mut r = HttpResponse::build(self.status);
        if self.status == StatusCode::UNAUTHORIZED {
            r.insert_header(("WWW-Authenticate", "Basic realm=\"LosOS Repos\""));
        }
        r.json(message(&self.message))
    }
}

impl From<Refusal> for Fail {
    fn from(refusal: Refusal) -> Fail {
        Fail {
            status: StatusCode::from_u16(refusal.status)
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            message: refusal.message,
        }
    }
}

impl From<anyhow::Error> for Fail {
    fn from(error: anyhow::Error) -> Fail {
        if let Some(exists) = error.downcast_ref::<super::db::Exists>() {
            return Refusal::taken(&exists.0).into();
        }
        tracing::error!(error = ?error, "LosOS Repos could not answer");
        Refusal::broken().into()
    }
}

impl From<std::io::Error> for Fail {
    fn from(error: std::io::Error) -> Fail {
        anyhow::Error::from(error).into()
    }
}

/// The `WWW-Authenticate` of a 401.
pub struct Challenge;

impl Challenge {
    /// Keep it for git: a browser, which says so in `Sec-Fetch-Mode`, would
    /// put its own password box over LosOS Login.
    ///
    /// # Errors
    /// What the route behind it fails with.
    pub async fn for_programs(
        req: ServiceRequest,
        next: Next<impl MessageBody>,
    ) -> Result<ServiceResponse<impl MessageBody>, actix_web::Error> {
        let page = req.headers().contains_key("sec-fetch-mode");
        let mut answer = next.call(req).await?;
        if page {
            answer.headers_mut().remove(header::WWW_AUTHENTICATE);
        }
        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::middleware::from_fn;
    use actix_web::test::{call_service, init_service, TestRequest};
    use actix_web::{web, App};

    #[actix_web::test]
    async fn git_is_challenged_and_a_page_is_not() {
        let refuse = || async { Err::<HttpResponse, Fail>(Fail::unauthorized("Sign in.")) };
        let app = App::new()
            .route("/", web::get().to(refuse))
            .wrap(from_fn(Challenge::for_programs));
        let app = init_service(app).await;
        let git = call_service(&app, TestRequest::get().uri("/").to_request()).await;
        assert_eq!(git.status(), StatusCode::UNAUTHORIZED);
        assert!(git.headers().contains_key(header::WWW_AUTHENTICATE));
        let page = TestRequest::get()
            .uri("/")
            .insert_header(("sec-fetch-mode", "cors"));
        let page = call_service(&app, page.to_request()).await;
        assert_eq!(page.status(), StatusCode::UNAUTHORIZED);
        assert!(!page.headers().contains_key(header::WWW_AUTHENTICATE));
    }
}
