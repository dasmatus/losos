use super::{
    header, json, store, web, Arc, Deserialize, Error, Forum, Frames, HttpRequest, HttpResponse,
    Person, Requests,
};

// ── Forms ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub(super) struct BodyForm {
    pub(super) body: String,
}

#[derive(Deserialize)]
pub(super) struct TopicForm {
    pub(super) title: String,
    pub(super) body: String,
}

#[derive(Deserialize)]
pub(super) struct CategoryForm {
    pub(super) slug: String,
    pub(super) name: String,
    #[serde(default)]
    pub(super) description: String,
    pub(super) kind: String,
}

#[derive(Deserialize)]
pub(super) struct ModerateForm {
    pub(super) pinned: Option<String>,
    pub(super) locked: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct ArticleForm {
    pub(super) title: String,
    #[serde(default)]
    pub(super) slug: String,
    #[serde(default)]
    pub(super) summary: String,
    pub(super) body: String,
}

/// What every form post checks and answers.
pub(super) struct Forms;

impl Forms {
    /// Whether the browser says another site sent this form (`Sec-Fetch-Site`,
    /// or an `Origin` that is not this host). Sign-in cookies ride along on
    /// such a request, so it is refused before anything changes.
    #[must_use]
    pub(super) fn cross_site(req: &HttpRequest) -> bool {
        match Requests::header(req, "sec-fetch-site") {
            "" | "same-origin" | "none" => {}
            _ => return true,
        }
        let origin = Requests::header(req, "origin");
        if origin.is_empty() || origin == "null" {
            return origin == "null";
        }
        let host = Requests::header(req, "host");
        url::Url::parse(origin)
            .ok()
            .and_then(|u| {
                let h = u.host_str()?.to_string();
                Some(match u.port() {
                    Some(p) => format!("{h}:{p}"),
                    None => h,
                })
            })
            .is_none_or(|o| !o.eq_ignore_ascii_case(host))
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
        if !gate.open {
            return Err(Box::new(Frames::no_store(HttpResponse::Conflict()).json(
                json!({
                    "error": "the box's connection does not allow writing",
                    "reason": gate.reason,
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
        let (path, anchor) = to.split_once('#').map_or((to, ""), |(p, a)| (p, a));
        let q = match result {
            Ok(done) => format!("done={done}"),
            Err(e) => format!(
                "failed={}",
                url::form_urlencoded::byte_serialize(e.to_string().as_bytes()).collect::<String>()
            ),
        };
        let anchor = if anchor.is_empty() {
            String::new()
        } else {
            format!("#{anchor}")
        };
        Forms::see_other(&format!("{path}?{q}{anchor}"))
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
