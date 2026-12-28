//! Custom roles: bundles of sections.

use crate::http::guard::Guard;
use crate::http::people::groups::Groups;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Custom roles: bundles of sections.
pub(in crate::http) struct Roles;

impl Roles {
    /// `POST /api/roles`: `{"id"?, "name", "sections"}`. Save a custom role,
    /// and move everyone who holds it to its new sections.
    pub(in crate::http) async fn post_roles(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let shape = r#"body must be JSON: {"id"?: "...", "name": "...", "sections": [...]}"#;
        Guard::guarded_as(&api, &req, "/api/roles", true, |who| {
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let (Some(name), Some(list)) = (
                doc.get("name").and_then(|v| v.as_str()),
                doc.get("sections").and_then(|v| v.as_array()),
            ) else {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            };
            let sections: Vec<String> = list
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            let id = doc.get("id").and_then(|v| v.as_str());
            let id = match api.roles.put(id, name, &sections) {
                Ok(id) => id,
                Err(e) => return Reply::error_response(&e),
            };
            let presets = api.roles.all();
            if let Some(preset) = presets.get(&id) {
                if let Err(e) =
                    Groups::regroup(&api, &id, &crate::roles::preset_groups(&id, preset))
                {
                    return Reply::error_response(&e);
                }
                api.moderation.note(
                    crate::login::now(),
                    who.audit_name(),
                    "role saved",
                    None,
                    preset.name(),
                );
            }
            HttpResponse::Ok()
                .json(serde_json::json!({ "id": id, "roles": Groups::presets_json(&presets) }))
        })
        .await
    }

    /// `POST /api/roles/remove`: `{"id"}`. Everyone who held the role keeps
    /// only their own account.
    pub(in crate::http) async fn post_roles_remove(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/roles/remove", true, |who| {
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let Some(id) = doc.get("id").and_then(|v| v.as_str()) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"id": "..."}"#,
                );
            };
            let Some(preset) = api.roles.all().remove(id) else {
                return Reply::error_response(
                    &crate::people::Refused::Unknown(id.to_string()).into(),
                );
            };
            if let Err(e) = Groups::regroup(&api, id, &["losos-account".to_string()]) {
                return Reply::error_response(&e);
            }
            if let Err(e) = api.roles.remove(id) {
                return Reply::error_response(&e);
            }
            api.moderation.note(
                crate::login::now(),
                who.audit_name(),
                "role removed",
                None,
                preset.name(),
            );
            HttpResponse::Ok()
                .json(serde_json::json!({ "roles": Groups::presets_json(&api.roles.all()) }))
        })
        .await
    }
}
