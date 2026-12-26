//! Disks, and growing onto them.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::losos::{cmd_grow, cmd_storage};
use actix_web::{web, HttpRequest, HttpResponse};

/// The body of `POST /api/storage/disks`.
#[derive(serde::Deserialize)]
pub(in crate::http) struct AddDiskBody {
    path: String,
    confirm: String,
}

/// Disks, and growing onto them.
pub(in crate::http) struct StorageRoutes;

impl StorageRoutes {
    /// Extend `/persist` into the volume group's free extents.
    ///
    /// Synchronous, unlike every other POST here: it is three short-lived commands
    /// rather than a supervised rebuild, so it returns the measured before/after
    /// sizes instead of a job id to poll.
    pub(in crate::http) async fn get_storage(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/storage", false, || {
            Reply::run(&api, cmd_storage)
        })
        .await
    }

    /// `GET /api/storage/disks`: every disk, and whether it may be added
    /// (`crate::add_disk`). Read-only.
    pub(in crate::http) async fn get_storage_disks(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/storage/disks", false, || {
            Reply::run(&api, crate::losos::cmd_disks)
        })
        .await
    }

    /// `POST /api/storage/disks`: add one blank disk to the box's storage and
    /// grow into it. Destructive for the named disk, so admin only, audited, and
    /// only with the disk's name typed back.
    pub(in crate::http) async fn post_storage_disks(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<AddDiskBody>,
    ) -> HttpResponse {
        let AddDiskBody { path, confirm } = body.into_inner();
        Guard::guarded(&api, &req, "/api/storage/disks", true, || {
            Reply::run(&api, |l| crate::losos::cmd_add_disk(l, &path, &confirm))
        })
        .await
    }

    pub(in crate::http) async fn post_grow(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/grow", true, || Reply::run(&api, cmd_grow)).await
    }
}
