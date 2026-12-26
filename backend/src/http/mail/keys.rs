//! `OpenPGP` keys for mail.

use crate::http::guard::Guard;
use crate::http::mail::person::MailPerson;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// `OpenPGP` keys for mail.
pub(in crate::http) struct MailKeys;

impl MailKeys {
    /// The vCards in `person`'s LosOS Contacts, every address book, asked of
    /// LosOS Cloud over its socket as them. Nothing when Cloud is not there.
    fn contact_cards(api: &Api, person: &crate::people::Person) -> Vec<String> {
        let user = if person.groups().iter().any(|g| g == crate::people::OWNER) {
            crate::app_names::OWNER_ACCOUNT
        } else {
            person.name().as_str()
        };
        let asked = api.backend.serialized(|b| {
            use crate::{losos::Losos as _, pins::CardAnswer};
            let (status, body) =
                b.cloud_request(&crate::pins::CloudRequest::AddressBooks { user })?;
            anyhow::ensure!(status == 207, "LosOS Cloud answered {status}");
            let mut cards = Vec::new();
            for href in CardAnswer::books(&String::from_utf8_lossy(&body), user) {
                let (status, body) =
                    b.cloud_request(&crate::pins::CloudRequest::Cards { user, href: &href })?;
                if status == 207 {
                    cards.extend(CardAnswer::cards(&String::from_utf8_lossy(&body)));
                }
            }
            Ok(cards)
        });
        asked.unwrap_or_else(|e| {
            tracing::debug!(error = %e, "no contacts to look for keys in");
            Vec::new()
        })
    }

    fn no_keys() -> HttpResponse {
        Reply::err(StatusCode::NOT_FOUND, "there is no mail on this box")
    }

    /// `GET /api/mail/keys`: the person's own key: public, and private locked
    /// with their passphrase; `{"key": null}` before they set one.
    pub(in crate::http) async fn get_mail_keys(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/keys", false, |who| {
            let person = match MailPerson::mail_person(&api, who) {
                Ok(p) => p,
                Err(resp) => return *resp,
            };
            let Some(keys) = &api.mail_keys else {
                return Self::no_keys();
            };
            match keys.mine(person.name()) {
                Ok(mine) => HttpResponse::Ok()
                    .insert_header(("Cache-Control", "private, no-store"))
                    .json(serde_json::json!({ "key": mine })),
                Err(r) => MailPerson::mail_refused(&r),
            }
        })
        .await
    }

    /// `PUT /api/mail/keys` `{"publicKey", "lockedKey"}`: set the person's key.
    /// The private key must be locked with a passphrase; the box seals it again
    /// in its credential store and publishes the public key in its WKD.
    pub(in crate::http) async fn put_mail_keys(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/keys", true, |who| {
            let person = match MailPerson::mail_person(&api, who) {
                Ok(p) => p,
                Err(resp) => return *resp,
            };
            let Some(keys) = &api.mail_keys else {
                return Self::no_keys();
            };
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let field = |k: &str| doc.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
            let address = api.mail.address(person.name()).unwrap_or_default();
            let sealed_to = api.credentials.key().ok().flatten();
            let done = crate::mail_pgp::check_own(field("publicKey"), field("lockedKey"), &address)
                .and_then(|own| keys.set(person.name(), &own, sealed_to))
                .and_then(|()| keys.mine(person.name()));
            match done {
                Ok(mine) => HttpResponse::Ok().json(serde_json::json!({ "key": mine })),
                Err(r) => MailPerson::mail_refused(&r),
            }
        })
        .await
    }

    /// `DELETE /api/mail/keys`: forget the person's key and unpublish it.
    pub(in crate::http) async fn delete_mail_keys(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/keys", true, |who| {
            let person = match MailPerson::mail_person(&api, who) {
                Ok(p) => p,
                Err(resp) => return *resp,
            };
            let Some(keys) = &api.mail_keys else {
                return Self::no_keys();
            };
            match keys.remove(person.name()) {
                Ok(()) => HttpResponse::Ok().json(serde_json::json!({ "key": null })),
                Err(r) => MailPerson::mail_refused(&r),
            }
        })
        .await
    }

    /// `GET /api/mail/keys/find?email=<address>`: the keys mail to that
    /// address can be encrypted with, and its signatures checked against, best
    /// first, each with where it was found.
    pub(in crate::http) async fn find_mail_keys(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/keys/find", false, |who| {
            let person = match MailPerson::mail_person(&api, who) {
                Ok(p) => p,
                Err(resp) => return *resp,
            };
            let Some(keys) = &api.mail_keys else {
                return Self::no_keys();
            };
            let email = web::Query::<std::collections::HashMap<String, String>>::from_query(
                req.query_string(),
            )
            .ok()
            .and_then(|q| q.get("email").cloned())
            .unwrap_or_default();
            match keys.find(person.name(), &email, || Self::contact_cards(&api, person)) {
            Ok(found) => HttpResponse::Ok().json(
                serde_json::json!({ "email": email.trim().to_ascii_lowercase(), "keys": found }),
            ),
            Err(r) => MailPerson::mail_refused(&r),
        }
        })
        .await
    }
}
