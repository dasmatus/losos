use super::{
    header, json, store, web, Arc, Error, Forum, Frames, HttpRequest, HttpResponse, Person,
    Requests,
};
use losos_forum_core::{outcome::Outcome, request::Origins};

// ── Forms ─────────────────────────────────────────────────────────────────

/// What every form post checks and answers.
pub(super) struct Forms;

impl Forms {
    /// Whether the browser says another site sent this form (`Sec-Fetch-Site`,
    /// or an `Origin` that is not this host). Sign-in cookies ride along on
    /// such a request, so it is refused before anything changes.
    #[must_use]
    pub(super) fn cross_site(req: &HttpRequest) -> bool {
        Origins::cross_site(
            Requests::header(req, "sec-fetch-site"),
            Requests::header(req, "origin"),
            Requests::header(req, "host"),
        )
    }

    /// Who may write now, or the answer that says why not.
    pub(super) fn writer(f: &Forum, req: &HttpRequest) -> Result<Person, Box<HttpResponse>> {
        if Forms::cross_site(req) {
            return Err(Box::new(
                Frames::no_store(HttpResponse::Forbidden()).body("cross-site form refused"),
            ));
        }
        let Some(who) = f.person(req) else {
            return Err(Box::new(Forms::see_other(&format!(
                "/auth/?rd={}",
                req.path()
            ))));
        };
        let gate = f.gate();
        if !gate.open() {
            return Err(Box::new(Frames::no_store(HttpResponse::Conflict()).json(
                json!({
                    "error": "the box's connection does not allow writing",
                    "reason": gate.reason(),
                }),
            )));
        }
        Ok(who)
    }

    pub(super) fn see_other(to: &str) -> HttpResponse {
        Frames::no_store(HttpResponse::SeeOther())
            .insert_header((header::LOCATION, to.to_string()))
            .finish()
    }

    /// Back to `to` with the outcome for the page to show.
    pub(super) fn back(to: &str, result: Result<&str, Error>) -> HttpResponse {
        Forms::see_other(&Outcome::address(to, result))
    }

    /// Runs blocking store work off the request threads.
    pub(super) async fn blocking<T: Send + 'static>(
        f: &web::Data<Forum>,
        work: impl FnOnce(&Forum) -> store::Result<T> + Send + 'static,
    ) -> store::Result<T> {
        let f = Arc::clone(f);
        web::block(move || work(&f))
            .await
            .unwrap_or_else(|e| Err(Error::Store(e.to_string())))
    }
}
