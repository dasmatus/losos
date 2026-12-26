//! Single sign-on for other Matrix apps (Element and the rest): the two
//! addresses lososd answers for it. The tickets are `crate::chat`'s.

use crate::http::chat::session::ChatSession;
use actix_web::{http::StatusCode, web, HttpRequest, HttpResponse};

use super::Api;
use crate::chat::Encoded as _;

/// The two addresses of single sign-on, as actix handlers.
pub(super) struct SingleSignOn;

impl SingleSignOn {
    /// `GET /api/chat/sso?redirectUrl=`: single sign-on for another Matrix app
    /// (Element and the rest). nginx sends Synapse's `/login/sso/redirect` here,
    /// with the person LosOS Login knows, or nobody. Nobody goes to LosOS Login
    /// and comes back; a person gets a one-time ticket and goes on to Synapse's
    /// CAS ticket address (`crate::chat::Chat::sso_ticket`).
    pub(super) async fn start(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        let query = url::form_urlencoded::parse(req.query_string().as_bytes())
            .find(|(k, _)| k == "redirectUrl")
            .map_or_default(|(_, v)| v.into_owned());
        let person = match ChatSession::chat_person(&api, &req, "/api/chat/sso", false) {
            Ok(p) => p,
            Err(refused) if refused.status() == StatusCode::UNAUTHORIZED => {
                // Back to the same address once signed in. https, because LosOS
                // Login's cookie is Secure.
                let host = req.connection_info().host().to_string();
                let back = format!(
                    "https://{host}/_matrix/client/v3/login/sso/redirect?redirectUrl={}",
                    query.encoded()
                );
                return HttpResponse::Found()
                    .insert_header((
                        "Location",
                        format!("https://{host}/auth/?rd={}", back.encoded()),
                    ))
                    .insert_header(("Cache-Control", "no-store"))
                    .finish();
            }
            Err(refused) => return *refused,
        };
        let api = api.clone();
        match web::block(move || api.chat.sso_ticket(&api.people, &person, &query)).await {
            Ok(Ok(next)) => HttpResponse::Found()
                .insert_header(("Location", next))
                .insert_header(("Cache-Control", "no-store"))
                .finish(),
            Ok(Err(e)) => ChatSession::chat_refused(&e),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// `GET /internal/chat/cas/proxyValidate?ticket=&service=`: Synapse's CAS
    /// question about a ticket from [`SingleSignOn::start`], on loopback. Never through
    /// nginx, which has no location for it.
    pub(super) fn check_ticket(api: &web::Data<Api>, req: &HttpRequest) -> HttpResponse {
        let mut ticket = String::new();
        let mut service = String::new();
        for (k, v) in url::form_urlencoded::parse(req.query_string().as_bytes()) {
            match k.as_ref() {
                "ticket" => ticket = v.into_owned(),
                "service" => service = v.into_owned(),
                _ => {}
            }
        }
        match api.chat.cas_validate(&ticket, &service) {
            Ok(xml) => HttpResponse::Ok()
                .content_type("application/xml; charset=utf-8")
                .insert_header(("Cache-Control", "no-store"))
                .body(xml),
            Err(e) => ChatSession::chat_refused(&e),
        }
    }
}
