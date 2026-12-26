//! Sending, filing and deleting mail.

use crate::http::guard::Guard;
use crate::http::mail::person::MailPerson;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};

/// Sending, filing and deleting mail.
pub(in crate::http) struct MailWrite;

impl MailWrite {
    /// `POST /api/mail/messages/{id}` `{"seen"?, "flagged"?, "mailbox"?}`.
    pub(in crate::http) async fn post_mail_message(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/messages", true, |who| {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let done = MailPerson::mail_person(&api, who)
                .and_then(|p| MailPerson::not_held(&api, p, &path))
                .map(|p| {
                    crate::mail::Change::parse(&doc).and_then(|c| api.mail.change(p, &path, &c))
                });
            match done {
                Ok(Ok(())) => HttpResponse::Ok().json(serde_json::json!({ "ok": true })),
                Ok(Err(r)) => MailPerson::mail_refused(&r),
                Err(resp) => *resp,
            }
        })
        .await
    }

    /// `DELETE /api/mail/messages/{id}`: to the bin, or out of it for good.
    pub(in crate::http) async fn delete_mail_message(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/messages", true, |who| {
            match MailPerson::mail_person(&api, who).map(|p| api.mail.delete(p, &path)) {
                Ok(Ok(())) => HttpResponse::Ok().json(serde_json::json!({ "ok": true })),
                Ok(Err(r)) => MailPerson::mail_refused(&r),
                Err(resp) => *resp,
            }
        })
        .await
    }

    /// `POST /api/mail/send` `{"to", "cc"?, "subject", "text", "inReplyTo"?,
    /// "attachments"?: [{"name", "type", "data": base64}]}`.
    pub(in crate::http) async fn post_mail_send(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/send", true, |who| {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let done = MailPerson::mail_person(&api, who).map(|p| {
                let autocrypt = api.mail_keys.as_ref().and_then(|k| {
                    let address = api.mail.address(p.name())?;
                    let key = k.public(p.name())?;
                    Some(crate::mail_pgp::Autocrypt::header(&address, &key.binary()))
                });
                crate::mail::Draft::parse(&doc)
                    .and_then(|d| api.mail.send(p, &d, autocrypt.as_deref()))
            });
            match done {
                Ok(Ok(())) => HttpResponse::Ok().json(serde_json::json!({ "ok": true })),
                Ok(Err(r)) => MailPerson::mail_refused(&r),
                Err(resp) => *resp,
            }
        })
        .await
    }

    /// Learn the key in the `Autocrypt:` header of a message its person opened.
    pub(in crate::http) fn learn_autocrypt(
        api: &Api,
        keys: &crate::mail_pgp::Keys,
        person: &crate::people::Person,
        message: &crate::mail::Message,
    ) {
        let (Some(header), Some(from)) = (message.autocrypt(), message.summary().from().first())
        else {
            return;
        };
        let own = api.mail.address(person.name()).unwrap_or_default();
        let sent = message
            .sent_at()
            .as_deref()
            .unwrap_or(message.summary().received_at());
        keys.learn(person.name(), &own, from.email(), sent, header);
    }
}
