//! Everyone's profiles, and changing one's own.

// Contract in docs/profiles.md. Anyone signed in may read everyone's, which
// is what makes a picture useful beside a name; only the person changes
// their own, and an administrator may take a picture down.

use crate::http::guard::Guard;
use crate::http::profile_page::ProfilePage;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Everyone's profiles, and changing one's own.
pub(in crate::http) struct ProfileRoutes;

impl ProfileRoutes {
    /// Everyone the people file lists and LosOS Login lets in, by name.
    fn shown_people(api: &Api) -> anyhow::Result<Vec<serde_json::Value>> {
        if !api.people.headers() {
            return Ok(Vec::new());
        }
        let profiles = api.profiles.all()?;
        let presets = api.roles.all();
        Ok(api
            .people
            .list()?
            .into_iter()
            .filter(|p| !p.disabled())
            .map(|p| {
                let profile = profiles.get(p.name()).cloned().unwrap_or_default();
                let mut shown = crate::profiles::render(&p, &profile);
                shown["roleName"] = serde_json::json!(crate::roles::role_of(p.groups())
                    .custom()
                    .as_ref()
                    .and_then(|id| presets.get(id).map(|r| r.name().clone())));
                shown
            })
            .collect())
    }

    /// A removed person's background: the look plugin keeps it as
    /// `looks/<name>.json` and `looks/<name>.img` in the state directory
    /// (`backend/plugins/look`). The name has passed `people::validate_name`.
    pub(in crate::http) fn forget_look(name: &str) -> std::io::Result<()> {
        let dir = std::path::PathBuf::from(
            std::env::var("LOSOS_STATE_DIR").unwrap_or_else(|_| "/var/lib/losos".into()),
        )
        .join("looks");
        for ext in ["json", "img"] {
            match std::fs::remove_file(dir.join(format!("{name}.{ext}"))) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// `GET /api/profiles`: everyone's profile.
    pub(in crate::http) async fn get_profiles(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(
            &api,
            &req,
            "/api/profiles",
            false,
            || match Self::shown_people(&api) {
                Ok(people) => HttpResponse::Ok().json(serde_json::json!({ "people": people })),
                Err(e) => Reply::error_response(&e),
            },
        )
        .await
    }

    /// `GET /api/profiles/{name}`: one person's profile, 404 for nobody.
    pub(in crate::http) async fn get_profile(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        let name = path.into_inner();
        Guard::guarded(
            &api,
            &req,
            "/api/profiles",
            false,
            || match Self::shown_people(&api) {
                Ok(people) => match people.into_iter().find(|p| p["name"] == name.as_str()) {
                    Some(p) => HttpResponse::Ok().json(p),
                    None => Reply::err(StatusCode::NOT_FOUND, &format!("{name} has no account")),
                },
                Err(e) => Reply::error_response(&e),
            },
        )
        .await
    }

    /// `GET /api/profiles/{name}/{kind}?v=N`: the picture or the banner. Cached
    /// hard, because a new one is a new `?v=`; any other `?v=` is a 404, so a
    /// cache never keeps bytes under a URL that names others.
    pub(in crate::http) async fn get_profile_image(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<(String, String)>,
    ) -> HttpResponse {
        let (name, kind) = path.into_inner();
        let version =
            web::Query::<std::collections::HashMap<String, String>>::from_query(req.query_string())
                .ok()
                .and_then(|q| q.get("v").and_then(|v| v.parse::<u64>().ok()));
        Guard::guarded(&api, &req, "/api/profiles", false, || {
            let Some(kind) = crate::profiles::Kind::parse(&kind) else {
                return Reply::err(
                    StatusCode::NOT_FOUND,
                    "a profile has a picture and a banner",
                );
            };
            if crate::people::validate_name(&name).is_err() {
                return Reply::err(StatusCode::NOT_FOUND, "no picture");
            }
            let listed = api
                .people
                .list()
                .map(|all| all.into_iter().any(|p| *p.name() == name && !p.disabled()));
            if !matches!(listed, Ok(true)) {
                return Reply::err(StatusCode::NOT_FOUND, "no picture");
            }
            let Some(version) = version else {
                return Reply::err(StatusCode::NOT_FOUND, "no picture");
            };
            match api.profiles.read_image(&name, kind, version) {
                Ok(Some((content_type, bytes))) => HttpResponse::Ok()
                    .content_type(content_type)
                    .insert_header(("Cache-Control", "private, max-age=31536000, immutable"))
                    .insert_header(("X-Content-Type-Options", "nosniff"))
                    .body(bytes),
                Ok(None) => Reply::err(StatusCode::NOT_FOUND, "no picture"),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/account/profile`: `{"pronouns", "about", "accent"}`, each
    /// optional, the caller's own.
    pub(in crate::http) async fn post_account_profile(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/account/profile", true, |who| {
            let Some(person) = who.person() else {
                return Reply::err(
                    StatusCode::CONFLICT,
                    "the spare key has no account of its own",
                );
            };
            if !api.people.headers() {
                return Reply::not_standalone();
            }
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let details = match crate::profiles::Details::parse(&doc) {
                Ok(d) => d,
                Err(why) => return Reply::err(StatusCode::BAD_REQUEST, &why),
            };
            match api.profiles.set_details(person.name(), &details, || {
                Self::still_listed(&api, person.name())
            }) {
                Ok(_) => ProfilePage::own(&api, person),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// Whether `name` is still in the people file, asked by the profile store
    /// under its lock so a change racing the person's removal is refused.
    pub(in crate::http) fn still_listed(api: &Api, name: &str) -> anyhow::Result<bool> {
        Ok(api.people.get(name)?.is_some())
    }
}
