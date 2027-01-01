//! `/api/me`: who is calling, and what their pages show.

use crate::http::devices::marks::LoginMarks;
use crate::http::guard::Guard;
use crate::http::people::groups::Groups;
use crate::http::people::moderation::ModerationView;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// `/api/me`: who is calling, and what their pages show.
pub(in crate::http) struct Me;

impl Me {
    /// The apps that are live on this box now, by name: mail and Mesh CI run
    /// only on the shared side, chat wherever it is on, and the admin
    /// UI draws their entries only when they are listed here. The spare key
    /// and an edge are nobody, so they get none.
    fn shared_apps(api: &Api) -> Vec<&'static str> {
        let mut apps = Vec::new();
        if api.mail.open().is_some() {
            apps.push("mail");
        }
        if api.chat.live() {
            apps.push("chat");
        }
        // Not shared-side apps: LosOS Cloud itself, and LosOS Contacts and
        // LosOS Calendar, its address books and calendars, on every box that
        // runs LosOS Cloud. Listed here because the sidebar draws the app
        // entries this list names.
        if api.contacts {
            apps.push("cloud");
            apps.push("contacts");
            apps.push("calendar");
        }
        // modules/ci.nix names the socket only while Mesh CI runs.
        if std::env::var_os("LOSOS_CI_SOCKET").is_some() {
            apps.push("ci");
        }
        // modules/forum.nix names the socket while LosOS Forum runs: the Forum
        // and the blogs are one service.
        if std::env::var_os("LOSOS_FORUM_SOCKET").is_some() {
            apps.push("forum");
            apps.push("blog");
        }
        apps
    }

    /// `GET /api/me`: who is signed in, and which sections they can use. The
    /// admin UI shows the panes these open and hides the rest.
    pub(in crate::http) async fn get_me(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/me", false, |who| {
            let all = || {
                crate::sections::usable(
                    &crate::people::Person::build()
                        .name(String::new())
                        .display_name(String::new())
                        .groups(vec![crate::people::ADMINS.to_string()])
                        .done(),
                )
            };
            match who {
                Principal::Spare => HttpResponse::Ok().json(serde_json::json!({
                    "name": null,
                    "displayName": null,
                    "groups": [],
                    "role": "admin",
                    "reports": ModerationView::open_reports(&api),
                    "admin": true,
                    "spareKey": true,
                    "sections": all(),
                    "standalone": api.people.headers(),
                    "managedBy": api.backend.joined_gateway(),
                })),
                Principal::Person(p) | Principal::Companion(p) | Principal::Backups(p) => {
                    // What holds them now, not at their last request: a page
                    // that has just added a passkey asks again to be let go.
                    let locked = if api.people.headers() {
                        LoginMarks::reconcile_login(&api);
                        LoginMarks::login_standing(
                            &api,
                            p.name(),
                            api.login.rules(),
                            crate::login::now(),
                        )
                        .2
                    } else {
                        Vec::new()
                    };
                    let sections = if locked.is_empty() {
                        crate::sections::usable(p)
                    } else {
                        vec!["account"]
                    };
                    let shown = crate::profiles::render(
                        &crate::people::Listed::build()
                            .name(p.name().clone())
                            .display_name(p.display_name().clone())
                            .email(String::new())
                            .groups(p.groups().clone())
                            .disabled(false)
                            .done(),
                        &api.profiles.get(p.name()).unwrap_or_default(),
                    );
                    HttpResponse::Ok().json(serde_json::json!({
                    "name": p.name(),
                    "displayName": p.display_name(),
                    "picture": shown["picture"],
                    "banner": shown["banner"],
                    "accent": shown["accent"],
                    "accentChosen": shown["accentChosen"],
                    "groups": p.groups(),
                    "role": shown["role"],
                    "roleName": Groups::role_name(&api, p.groups()),
                    "reports": if sections.contains(&"moderation") {
                        ModerationView::open_reports(&api)
                    } else {
                        0
                    },
                    "admin": who.is_admin() && locked.is_empty(),
                    "spareKey": false,
                    "companion": matches!(who, Principal::Companion(_)),
                    "sections": sections,
                    "standalone": api.people.headers(),
                    "managedBy": api.backend.joined_gateway(),
                    "locked": locked,
                    "shared": if locked.is_empty() { Self::shared_apps(&api) } else { Vec::new() },
                }))
                }
                Principal::Edge => HttpResponse::Ok().json(serde_json::json!({
                    "name": null,
                    "displayName": null,
                    "groups": [],
                    "admin": false,
                    "spareKey": false,
                    "edge": true,
                    "sections": crate::sections::names()
                        .into_iter()
                        .filter(|s| crate::sections::edge_allows("POST", s))
                        .collect::<Vec<_>>(),
                    "standalone": api.people.headers(),
                })),
                // The gate lets a joined computer read the people list alone.
                Principal::Directory(_) => {
                    Reply::err(StatusCode::FORBIDDEN, "a joined computer is nobody")
                }
            }
        })
        .await
    }
}
