//! A person's own profile page: the accolades, words and showcases they
//! put on it (`crate::profiles`).

use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

use super::{err, error_response, gate_at, not_standalone, role_name, still_listed, Api, Guard};
use crate::people::{Person, Refused};
use crate::profiles::PageChange;

pub(super) struct ProfilePage;

impl ProfilePage {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/account/page", web::post().to(ProfilePage::change));
    }

    /// `POST /api/account/page`: the caller's own page, part by part.
    async fn change(api: web::Data<Api>, req: HttpRequest, body: web::Bytes) -> HttpResponse {
        let who = match gate_at(&api, &req, "/api/account/page", None, true) {
            Ok(who) => who,
            Err(refused) => return *refused,
        };
        let answer = match who.person().cloned() {
            Some(person) => ProfilePage::save(api.clone(), person, body).await,
            None => err(
                StatusCode::CONFLICT,
                "the spare key has no account of its own",
            ),
        };
        Guard::audit_outcome(&api, &req, "/api/account/page", &answer, &who);
        answer
    }

    /// The file is written off the workers that answer requests.
    async fn save(api: web::Data<Api>, person: Person, body: web::Bytes) -> HttpResponse {
        if !api.people.headers() {
            return not_standalone();
        }
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        let change = match PageChange::parse(&doc) {
            Ok(change) => change,
            Err(why) => return err(StatusCode::BAD_REQUEST, &why),
        };
        let (store, name) = (api.clone(), person.name().clone());
        let kept = web::block(move || {
            let listed = || still_listed(&store, &name);
            store.profiles.set_page(&name, change, listed)
        });
        match kept.await {
            Ok(Ok(_)) => ProfilePage::own(&api, &person),
            Ok(Err(why)) => error_response(&why),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// The caller's own profile as every page shows it.
    pub(super) fn own(api: &Api, person: &Person) -> HttpResponse {
        let listed = match api.people.list() {
            Ok(all) => all.into_iter().find(|p| *p.name() == *person.name()),
            Err(why) => return error_response(&why),
        };
        let Some(listed) = listed else {
            return error_response(&Refused::Unknown(person.name().clone()).into());
        };
        match api.profiles.get(person.name()) {
            Ok(profile) => {
                let mut shown = crate::profiles::render(&listed, &profile);
                shown["roleName"] = serde_json::json!(role_name(api, listed.groups()));
                HttpResponse::Ok().json(shown)
            }
            Err(why) => error_response(&why),
        }
    }
}
