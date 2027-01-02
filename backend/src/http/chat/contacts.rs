//! The people pickers.

// The book is LosOS Cloud's (`crate::cloud::contacts`); lososd answers only
// the pickers, which also offer the people on the box. `signed-in` in
// sections.json: the spare key and the edge have no book.

use crate::http::asked::Asked;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// The people pickers.
pub(in crate::http) struct ContactPicker;

impl ContactPicker {
    /// Everyone on this box, as people pickers offer them: their chat ID where
    /// chat runs, their address where mail does.
    pub(in crate::http) fn contacts_neighbours(api: &Api) -> Vec<crate::contacts::Neighbour> {
        let Ok(everyone) = api.people.list() else {
            return Vec::new();
        };
        let chat = api.chat.live();
        everyone
            .into_iter()
            .filter(|p| !p.disabled() && !p.groups().iter().any(|g| g == crate::people::LOCKED))
            .map(|p| {
                let shown =
                    crate::profiles::render(&p, &api.profiles.get(p.name()).unwrap_or_default());
                crate::contacts::Neighbour::build()
                    .account(Some(crate::app_names::Profile::account_of(&p)))
                    .box_name(None)
                    .email(api.mail.address(p.name()))
                    .picture(shown["picture"].as_str().map(str::to_string))
                    .matrix_id(chat.then(|| api.chat.user_id(p.name()).ok()).flatten())
                    .display_name(p.display_name().clone())
                    .name(p.into_name())
                    .done()
            })
            .collect()
    }

    /// `GET /api/contacts/suggest?q=&want=any|email|matrix|mesh|box|repos&limit=8`:
    /// the people a picker offers, the caller's contacts (from LosOS Cloud)
    /// and the people on this box, best match first, or for `repos` those of
    /// the paired boxes too. `{"contacts": [...]}`.
    pub(in crate::http) async fn get_contacts_suggest(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        let mut person = None;
        let refused = Guard::guarded_as(
            &api,
            &req,
            "/api/contacts/suggest",
            false,
            |who| match who.person() {
                Some(p) => {
                    person = Some(p.clone());
                    HttpResponse::Ok().finish()
                }
                None => Reply::err(
                    StatusCode::FORBIDDEN,
                    "sign in with LosOS Login to use your contacts",
                ),
            },
        )
        .await;
        let Some(person) = person else {
            return refused;
        };
        let q = Asked::query_map(&req);
        let text = q.get("q").cloned().unwrap_or_default();
        let want = crate::cloud::contacts::Want::parse(q.get("want").map_or("", String::as_str));
        let limit = q
            .get("limit")
            .and_then(|l| l.parse::<usize>().ok())
            .unwrap_or(8);
        let worker = api.clone();
        let found = web::block(move || {
            let book = if worker.contacts {
                // The owner's LosOS Cloud account is the owner's own
                // (`modules/app-sign-in.nix`); everyone else's is their name.
                let login = if person.groups().iter().any(|g| g == crate::people::OWNER) {
                    crate::app_names::OWNER_ACCOUNT.to_string()
                } else {
                    person.name().clone()
                };
                crate::contacts::Book::matches(&mut worker.backend.clone(), &login, &text, want)
            } else {
                crate::cloud::contacts::Matches::default()
            };
            let mut neighbours = Self::contacts_neighbours(&worker);
            if want == crate::cloud::contacts::Want::Repos {
                neighbours.extend(worker.mesh_people.everyone());
            }
            book.suggest(&neighbours, person.name(), &text, want, limit)
        })
        .await;
        match found {
            Ok(found) => HttpResponse::Ok()
                .insert_header(("Cache-Control", "no-store"))
                .json(serde_json::json!({ "contacts": found })),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }
}
