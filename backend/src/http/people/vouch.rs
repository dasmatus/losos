//! People vouched for by the box they come from.

use crate::http::guard::Guard;
use crate::http::people::groups::Groups;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// The body of `POST /api/people/vouch`: one signed assertion, typed so the
/// request cannot bring in an arbitrary JSON value.
#[derive(serde::Deserialize)]
pub(in crate::http) struct PeopleVouchInput {
    assertion: String,
}

/// People vouched for by the box they come from.
pub(in crate::http) struct Vouching;

impl Vouching {
    /// `POST /api/people/vouch`: apply a signed identity fact from a home box.
    /// The assertion carries no password; the account gets one nobody knows. The
    /// route is admin-only in `sections.json` and audited by `guarded_as`.
    pub(in crate::http) async fn post_people_vouch(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let shape = r#"body must be JSON: {"assertion": "signed assertion"}"#;
        Guard::guarded_as(&api, &req, "/api/people/vouch", true, |who| {
            use crate::vouched::{Assertion, IssuerKeys, Refusal, Word};
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let Ok(input) = serde_json::from_slice::<PeopleVouchInput>(&body) else {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            };
            let wire = input.assertion.as_str();
            if wire.trim().is_empty() {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            }
            let refused = |why: Refusal| {
                let status = match why {
                    Refusal::Format | Refusal::Expired => StatusCode::BAD_REQUEST,
                    _ => StatusCode::FORBIDDEN,
                };
                Reply::err(status, why.detail())
            };
            let Ok(raw_keys) = std::env::var(Word::KeysVariable.as_str()) else {
                return Reply::err(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "this box accepts no vouched issuers",
                );
            };
            let keys = match IssuerKeys::from_json(&raw_keys) {
                Ok(keys) => keys,
                Err(why) => return refused(why),
            };
            let issuer = match Assertion::issuer(wire) {
                Ok(issuer) => issuer,
                Err(why) => return refused(why),
            };
            let Some(key) = keys.get(&issuer) else {
                return Reply::err(
                    StatusCode::FORBIDDEN,
                    "this box does not accept assertions from that issuer",
                );
            };
            let existing = match api.people.vouched() {
                Ok(existing) => existing,
                Err(e) => return Reply::error_response(&e),
            };
            let now = crate::login::now();
            let checked = match Assertion::verify_with_existing(wire, key, now, &existing) {
                Ok(checked) => checked,
                Err(why) => return refused(why),
            };
            let by = who.person().map(|p| p.name().as_str());
            if let Err(e) = api.people.vouch(
                checked.name(),
                checked.claims().display_name(),
                checked.claims().email(),
                checked.claims().groups(),
                checked.claims().sequence(),
                by,
            ) {
                return Reply::error_response(&e);
            }
            api.moderation.note(
                now,
                who.audit_name(),
                "role",
                Some(checked.name()),
                &Groups::role_words(&api, checked.claims().groups()),
            );
            HttpResponse::Ok().json(serde_json::json!({
                "name": checked.name(),
                "issuer": issuer,
                "groups": checked.claims().groups(),
                "sequence": checked.claims().sequence(),
            }))
        })
        .await
    }
}
