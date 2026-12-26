//! A moderator's decision on a report.

use crate::http::chat::session::ChatSession;
use crate::http::guard::Guard;
use crate::http::mail::person::MailPerson;
use crate::http::people::moderation::ModerationView;
use crate::http::reply::Reply;
use crate::http::{Api, Principal};
use crate::moderation::{Act, App, Report};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// A moderator's decision on a report.
pub(in crate::http) struct Reports;

impl Reports {
    /// `POST /api/moderation/reports/{id}`: `{"action": "hide" | "release" |
    /// "dismiss" | "resolve"}`. Hiding holds a mail in the recipient's
    /// Quarantine, redacts a chat message as its sender, or takes a picture
    /// down, without anything of it reaching the moderator.
    pub(in crate::http) async fn post_moderation_report(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/moderation/reports", true, |who| {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let Some(act) = doc
                .get("action")
                .and_then(|v| v.as_str())
                .and_then(Act::parse)
            else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"action": "hide|release|dismiss|resolve"}"#,
                );
            };
            let Some(report) = api.moderation.find(&path) else {
                return Reply::err(StatusCode::NOT_FOUND, "no such report");
            };
            if let Err(r) = act.check(&report) {
                return Reply::error_response(&r.into());
            }
            if let Err(refused) = Self::carry_out(&api, who, &report, act) {
                return *refused;
            }
            match api
                .moderation
                .settle(report.id(), act, who.audit_name(), crate::login::now())
            {
                Ok(done) => HttpResponse::Ok().json(done),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// Do to the reported thing what the moderator asked: hold or release the
    /// mail, redact the message, take the picture down.
    fn carry_out(
        api: &Api,
        who: &Principal,
        report: &Report,
        act: Act,
    ) -> Result<(), Box<HttpResponse>> {
        match (report.app(), act) {
            (App::Mail, Act::Hide | Act::Release) => {
                let Ok(Some(owner)) = api.people.get(report.by()) else {
                    return Err(Box::new(Reply::err(
                        StatusCode::CONFLICT,
                        "the person who reported it has no account on this box now",
                    )));
                };
                let hold = act == Act::Hide;
                let moved = if hold {
                    api.mail.hold(&owner, report.reference())
                } else {
                    api.mail.release(&owner, report.reference())
                };
                if let Err(r) = moved {
                    return Err(Box::new(MailPerson::mail_refused(&r)));
                }
                if let Err(e) = api
                    .moderation
                    .hold_mail(owner.name(), report.reference(), hold)
                {
                    return Err(Box::new(Reply::error_response(&e)));
                }
            }
            (App::Chat, Act::Hide) => {
                let Some(place) = crate::chat::EventRef::parse(report.reference()) else {
                    return Err(Box::new(Reply::err(
                        StatusCode::CONFLICT,
                        "the report does not say which room the message is in",
                    )));
                };
                let Some(about) = report.about().as_deref() else {
                    return Err(Box::new(Reply::err(
                        StatusCode::CONFLICT,
                        "the message is from someone on another box; \
                 leave the room or ask its admins",
                    )));
                };
                ModerationView::moderated(api, who, about)?;
                if let Err(e) =
                    api.chat
                        .redact(about, place.room(), place.event(), "Hidden by a moderator")
                {
                    return Err(Box::new(ChatSession::chat_refused(&e)));
                }
            }
            (App::Profile, Act::Hide) => {
                let Some(about) = report.about().as_deref() else {
                    return Err(Box::new(Reply::err(
                        StatusCode::CONFLICT,
                        "the report names nobody's profile",
                    )));
                };
                let Some(part) = crate::profiles::Part::parse(report.reference()) else {
                    return Err(Box::new(Reply::err(
                        StatusCode::CONFLICT,
                        "a picture, a banner or the accolades can be taken down; \
                 the rest is its owner's",
                    )));
                };
                ModerationView::moderated(api, who, about)?;
                if let Err(e) = api.profiles.take_down(about, part) {
                    return Err(Box::new(Reply::error_response(&e)));
                }
            }
            _ => {}
        }
        Ok(())
    }
}
