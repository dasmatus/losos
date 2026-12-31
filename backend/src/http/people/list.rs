//! The Users pane's list, and adding a person to it.

use crate::http::devices::marks::LoginMarks;
use crate::http::guard::Guard;
use crate::http::people::groups::Groups;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// The Users pane's list, and adding a person to it.
pub(in crate::http) struct PeopleList;

impl PeopleList {
    /// `GET /api/people`: everyone in the people file, and the sections they
    /// can be given.
    pub(in crate::http) async fn get_people(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/people", false, |who| {
            let people = if api.people.headers() {
                match api.people.list() {
                    Ok(p) => p,
                    Err(e) => return Reply::error_response(&e),
                }
            } else {
                Vec::new()
            };
            let rules = api.login.rules();
            let now = crate::login::now();
            let profiles = api.profiles.all().unwrap_or_default();
            let presets = api.roles.all();
            let holds = api.moderation.holds();
            let marks = api.pictures.marks().unwrap_or_default();
            let people: Vec<serde_json::Value> = people
                .into_iter()
                .map(|p| {
                    let (factors, set_at, reasons) =
                        LoginMarks::login_standing(&api, p.name(), rules, now);
                    let mut row = serde_json::to_value(&p).unwrap_or_default();
                    row["twoFactor"] = serde_json::json!(factors.any());
                    row["passwordSetAt"] = serde_json::json!(set_at);
                    row["locked"] = serde_json::json!(reasons);
                    let shown = crate::profiles::render(
                        &p,
                        &profiles.get(p.name()).cloned().unwrap_or_default(),
                    );
                    row["picture"] = shown["picture"].clone();
                    row["accent"] = shown["accent"].clone();
                    row["banner"] = shown["banner"].clone();
                    row["role"] = shown["role"].clone();
                    row["roleName"] = serde_json::json!(crate::roles::role_of(p.groups())
                        .custom()
                        .as_ref()
                        .and_then(|id| presets.get(id).map(|r| r.name().clone())));
                    let held = holds.get(p.name()).cloned().unwrap_or_default();
                    row["muted"] = serde_json::json!(held
                        .muted()
                        .as_ref()
                        .filter(|_| api.moderation.muted(p.name(), now).is_some()));
                    row["suspended"] = serde_json::json!(held.suspended());
                    row["age"] = serde_json::json!(marks.get(p.name()));
                    row
                })
                .collect();
            HttpResponse::Ok().json(serde_json::json!({
                "standalone": api.people.headers(),
                "you": who.person().map(|p| p.name().clone()),
                "sections": crate::sections::names(),
                "roles": Groups::presets_json(&presets),
                "rules": rules,
                "people": people,
            }))
        })
        .await
    }

    /// `POST /api/people`: add someone. Body `{"name", "displayName",
    /// "password", "groups"}`. Their address is made for them
    /// (`crate::people::MailDomain`).
    pub(in crate::http) async fn post_person(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let shape = r#"body must be JSON: {"name": "...", "displayName": "...", "password": "...", "groups": [...]}"#;
        Guard::guarded(&api, &req, "/api/people", true, || {
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let Ok(doc) = serde_json::from_slice::<serde_json::Value>(&body) else {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            };
            let field = |k: &str| doc.get(k).and_then(|v| v.as_str()).map(str::trim);
            let (Some(name), Some(password)) =
                (field("name"), doc.get("password").and_then(|p| p.as_str()))
            else {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            };
            if let Err(e) = crate::people::validate_name(name) {
                return Reply::err(StatusCode::BAD_REQUEST, &e);
            }
            let secret = match api.new_password(name, password) {
                Ok(s) => s,
                Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &e),
            };
            let groups = match Groups::requested_groups(&api, &doc) {
                Ok(g) => g,
                Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &e),
            };
            let email = api.mail_domain.address(name);
            let display = field("displayName").unwrap_or("");
            let refs: Vec<&str> = groups.iter().map(String::as_str).collect();
            match api.people.add(name, display, &email, &secret, &refs) {
                Ok(()) => {
                    LoginMarks::note_password(&api, name);
                    // A repository can be shared with them before they first open
                    // LosOS Repos.
                    LoginMarks::sync_names_later(api.clone(), Some(name.to_string()));
                    HttpResponse::Ok().json(serde_json::json!({ "name": name }))
                }
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }
}
