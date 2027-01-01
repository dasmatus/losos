//! Reports: sending one, and the moderators' list of them.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// Reports: sending one, and the moderators' list of them.
pub(in crate::http) struct ModerationView;

impl ModerationView {
    /// How many reports wait for a moderator.
    pub(in crate::http) fn open_reports(api: &Api) -> usize {
        api.moderation
            .reports()
            .iter()
            .filter(|r| r.state() == crate::moderation::State::Open)
            .count()
    }

    /// `POST /api/reports`: `{"app", "ref", "reason", "about"?, "note"?}` from
    /// anyone signed in. The report names the thing; it never carries it.
    pub(in crate::http) async fn post_report(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/reports", true, |who| {
            let Some(person) = who.person() else {
                return Reply::err(
                    StatusCode::CONFLICT,
                    "the spare key is nobody; sign in with LosOS Login to report something",
                );
            };
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let new = match crate::moderation::NewReport::parse(&doc, |name| {
                crate::people::validate_name(name).is_ok()
            }) {
                Ok(n) => n,
                Err(e) => return Reply::error_response(&e.into()),
            };
            match api
                .moderation
                .report(person.name(), new, crate::login::now())
            {
                Ok(id) => HttpResponse::Ok().json(serde_json::json!({ "id": id })),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// The caller's role, for what they may do to whom. The spare key acts as
    /// an administrator.
    fn actor_role(who: &Principal) -> crate::roles::Role {
        who.person().map_or(crate::roles::Role::Admin, |p| {
            crate::roles::role_of(p.groups()).role()
        })
    }

    /// `name`'s entry, if the caller may moderate them, or the answer that
    /// says why not.
    pub(in crate::http) fn moderated(
        api: &Api,
        who: &Principal,
        name: &str,
    ) -> Result<crate::people::Listed, Box<HttpResponse>> {
        if !api.people.headers() {
            return Err(Box::new(Reply::not_standalone()));
        }
        let listed = match api.people.list() {
            Ok(all) => all.into_iter().find(|p| *p.name() == name),
            Err(e) => return Err(Box::new(Reply::error_response(&e))),
        };
        let Some(listed) = listed else {
            return Err(Box::new(Reply::error_response(
                &crate::people::Refused::Unknown(name.to_string()).into(),
            )));
        };
        if who.person().is_some_and(|p| *p.name() == name) {
            return Err(Box::new(Reply::err(
                StatusCode::CONFLICT,
                "you cannot mute or suspend yourself",
            )));
        }
        let target = crate::roles::role_of(listed.groups()).role();
        if !crate::roles::may_moderate(Self::actor_role(who), target) {
            return Err(Box::new(Reply::err(
                StatusCode::FORBIDDEN,
                "moderators act on members and guests; an administrator can help with the rest",
            )));
        }
        Ok(listed)
    }

    /// `GET /api/moderation`: the reports, everyone with what holds them, and
    /// the newest lines of the log.
    pub(in crate::http) async fn get_moderation(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/moderation", false, |who| {
            let now = crate::login::now();
            let actor = Self::actor_role(who);
            let you = who.person().map(|p| p.name().clone());
            let people = if api.people.headers() {
                api.people.list().unwrap_or_default()
            } else {
                Vec::new()
            };
            let profiles = api.profiles.all().unwrap_or_default();
            let presets = api.roles.all();
            let holds = api.moderation.holds();
            let people: Vec<serde_json::Value> = people
                .into_iter()
                .map(|p| {
                    let profile = profiles.get(p.name()).cloned().unwrap_or_default();
                    let mut row = crate::profiles::render(&p, &profile);
                    let standing = crate::roles::role_of(p.groups());
                    row["roleName"] = serde_json::json!(standing
                        .custom()
                        .as_ref()
                        .and_then(|id| presets.get(id).map(|r| r.name().clone())));
                    let held = holds.get(p.name()).cloned().unwrap_or_default();
                    row["muted"] = serde_json::json!(held
                        .muted()
                        .as_ref()
                        .filter(|_| api.moderation.muted(p.name(), now).is_some()));
                    row["suspended"] = serde_json::json!(held.suspended());
                    row["disabled"] = serde_json::json!(p.disabled());
                    row["actionable"] = serde_json::json!(
                        you.as_deref() != Some(p.name().as_str())
                            && crate::roles::may_moderate(actor, standing.role())
                    );
                    row
                })
                .collect();
            HttpResponse::Ok().json(serde_json::json!({
                "standalone": api.people.headers(),
                "you": you,
                "admin": who.is_admin(),
                "hides": if api.chat.live() {
                    serde_json::json!(["mail", "chat", "profile"])
                } else {
                    serde_json::json!(["mail", "profile"])
                },
                "reports": api.moderation.reports(),
                "people": people,
                "log": api.moderation.log(crate::moderation::Limit::LogShown.value()),
            }))
        })
        .await
    }
}
