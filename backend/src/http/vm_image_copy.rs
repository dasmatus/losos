//! `/api/vms/images/cloud`: a disk image picked from LosOS Cloud, copied to
//! the edge by the box itself.

use super::vm_images::Ticket;
use super::vms::bodies::Bodies;
use super::{Api, Guard, Principal};
use crate::http::gate::Gate;
use crate::http::reply::Reply;
use crate::vm_upload::cloud_file::CloudFile;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use anyhow::Context;

/// `POST /api/vms/images/cloud`'s body.
#[derive(serde::Deserialize)]
struct FromCloud {
    /// The file, among the caller's own in LosOS Cloud.
    path: String,
    /// What the image is called on the Machines page.
    name: String,
    #[serde(default)]
    efi: bool,
}

/// `DELETE /api/vms/images/cloud`'s query.
#[derive(serde::Deserialize)]
struct WhichCopy {
    id: String,
}

/// The LosOS Cloud account an image is copied from.
struct ImageLogin;

impl ImageLogin {
    /// Whose LosOS Cloud files an image may come from: the caller's own,
    /// and the owner's for the spare key. Nobody else's, and none for a
    /// caller that is not a person at this box.
    fn of(who: &Principal) -> Option<String> {
        matches!(who, Principal::Person(_) | Principal::Spare).then(|| who.cloud_user())
    }
}

impl super::Routes {
    /// The copy's start, its progress and its end.
    pub(super) fn image_copies(cfg: &mut web::ServiceConfig) {
        cfg.service(
            web::resource("/api/vms/images/cloud")
                .app_data(Bodies::config())
                .route(web::get().to(Self::get_image_copy))
                .route(web::post().to(Self::post_image_copy))
                .route(web::delete().to(Self::delete_image_copy)),
        );
    }

    /// `GET /api/vms/images/cloud`: the running copy, or the last one.
    async fn get_image_copy(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/vms/images/cloud", false, || {
            HttpResponse::Ok().json(api.image_copies.view())
        })
        .await
    }

    /// `DELETE /api/vms/images/cloud?id=`: call that copy off, or dismiss it
    /// once it ended.
    async fn delete_image_copy(
        api: web::Data<Api>,
        req: HttpRequest,
        which: web::Query<WhichCopy>,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/vms/images/cloud", true, || {
            HttpResponse::Ok().json(api.image_copies.stop(&which.id))
        })
        .await
    }

    /// `POST /api/vms/images/cloud` `{path, name, efi?}`: copy a file of the
    /// caller's own from LosOS Cloud to the edge. Answers once the copy has
    /// started; the page reads how far it is from the `GET`.
    async fn post_image_copy(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<FromCloud>,
    ) -> HttpResponse {
        let route = "/api/vms/images/cloud";
        let who = match Gate::gate_at(&api, &req, route, None, true) {
            Ok(who) => who,
            Err(refused) => return *refused,
        };
        let answer = Self::begin_copy(&api, &who, body.into_inner()).await;
        Guard::audit_outcome(&api, &req, route, &answer, &who);
        answer
    }

    async fn begin_copy(api: &web::Data<Api>, who: &Principal, wanted: FromCloud) -> HttpResponse {
        let Some(login) = ImageLogin::of(who) else {
            return Reply::err(
                StatusCode::FORBIDDEN,
                "only a person can send one of their own files",
            );
        };
        let starting = api.clone();
        let begun = web::block(move || wanted.start(&starting, &login)).await;
        match begun.map_err(anyhow::Error::from).flatten() {
            Ok(()) => HttpResponse::Accepted().json(api.image_copies.view()),
            Err(error) => Reply::error_response(&error),
        }
    }
}

impl FromCloud {
    /// Open the file, take the box's one place and the edge's ticket, then
    /// leave the copy to its own thread.
    fn start(self, api: &web::Data<Api>, login: &str) -> anyhow::Result<()> {
        let file = CloudFile::open(login, &self.path)?;
        let copy = api.image_copies.begin(self.name.trim(), file.size())?;
        let begun = Ticket::take(api, &self.name, self.efi).and_then(|ticket| {
            match ticket.open(file.size()) {
                Ok(pipe) => Ok((ticket, pipe)),
                Err(error) => {
                    ticket.give_back(api);
                    Err(error)
                }
            }
        });
        let (ticket, pipe) = begun.inspect_err(|_| api.image_copies.forget(&copy))?;
        let (carried, shared) = (copy.clone(), api.clone());
        std::thread::Builder::new()
            .name("image-copy".to_string())
            .spawn(move || {
                let end = carried.carry(file, pipe);
                shared
                    .image_copies
                    .settle(&carried, end, || ticket.give_back(&shared));
            })
            .map(drop)
            .inspect_err(|_| {
                // The ticket went with the thread; the edge drops it in time.
                api.image_copies.forget(&copy);
            })
            .context("starting the copy")
    }
}
