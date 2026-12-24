//! `/api/vms/images/cloud`: a disk image picked from LosOS Cloud, copied to
//! the edge by the box itself.

use super::vm_images::Ticket;
use super::{audit_outcome, err, error_response, gate_at, guarded, Api, Principal};
use crate::vm_upload::cloud_file::CloudFile;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use anyhow::Context;
use std::future::ready;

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

impl Principal {
    /// Whose LosOS Cloud files an image may come from: the caller's own,
    /// and the owner's for the spare key. Nobody else's, and none for a
    /// caller that is not a person at this box.
    fn image_login(&self) -> Option<String> {
        matches!(self, Principal::Person(_) | Principal::Spare).then(|| self.cloud_user())
    }
}

impl super::Routes {
    /// The copy's start, its progress and its end.
    pub(super) fn image_copies(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/vms/images/cloud", web::get().to(Self::get_image_copy))
            .route(
                "/api/vms/images/cloud",
                web::post().to(Self::post_image_copy),
            )
            .route(
                "/api/vms/images/cloud",
                web::delete().to(Self::delete_image_copy),
            );
    }

    /// `GET /api/vms/images/cloud`: the running copy, or the last one.
    async fn get_image_copy(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        ready(()).await;
        guarded(&api, &req, "/api/vms/images/cloud", false, || {
            HttpResponse::Ok().json(api.image_copies.view())
        })
    }

    /// `DELETE /api/vms/images/cloud`: call the copy off, or dismiss one
    /// that ended.
    async fn delete_image_copy(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        ready(()).await;
        guarded(&api, &req, "/api/vms/images/cloud", true, || {
            api.image_copies.stop();
            HttpResponse::Ok().json(api.image_copies.view())
        })
    }

    /// `POST /api/vms/images/cloud` `{path, name, efi?}`: copy a file of the
    /// caller's own from LosOS Cloud to the edge. Answers once the copy has
    /// started; the page reads how far it is from the `GET`.
    async fn post_image_copy(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let route = "/api/vms/images/cloud";
        let who = match gate_at(&api, &req, route, None, true) {
            Ok(who) => who,
            Err(refused) => return *refused,
        };
        let answer = Self::begin_copy(&api, &who, &body).await;
        audit_outcome(&api, &req, route, &answer, &who);
        answer
    }

    async fn begin_copy(api: &web::Data<Api>, who: &Principal, body: &[u8]) -> HttpResponse {
        let Ok(wanted) = serde_json::from_slice::<FromCloud>(body) else {
            return err(
                StatusCode::BAD_REQUEST,
                "the request body is missing a required field",
            );
        };
        let Some(login) = who.image_login() else {
            return err(
                StatusCode::FORBIDDEN,
                "only a person can send one of their own files",
            );
        };
        let starting = api.clone();
        let begun = web::block(move || wanted.start(&starting, &login)).await;
        match begun.map_err(anyhow::Error::from).flatten() {
            Ok(()) => HttpResponse::Accepted().json(api.image_copies.view()),
            Err(error) => error_response(&error),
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
                if !carried.carry(file, pipe) {
                    ticket.give_back(&shared);
                }
            })
            .map(drop)
            .inspect_err(|_| api.image_copies.forget(&copy))
            .context("starting the copy")
    }
}
