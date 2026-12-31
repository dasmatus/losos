//! The routes that keep an address of their own under `/api/v1`, because
//! what calls them speaks no GraphQL. `kept.json` has each one's reason.

use actix_web::web;

use crate::forge::pictures::{linked::LinkedPictures, Pictures};
use crate::forge::sources::Sources;
use crate::forge::{api, matrix, tracker, wiki};

/// Those routes.
pub(super) struct Kept;

impl Kept {
    /// One scope, which answers 404 for everything else under it.
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        let scope = web::scope("/api/v1")
            .route("/version", web::get().to(api::version))
            .route("/attachments/{uuid}", web::get().to(api::get_attachment))
            .route(
                "/repos/{owner}/{repo}/wiki/raw/{file:.*}",
                web::get().to(wiki::raw),
            )
            .route(
                "/repos/{owner}/{repo}/raw/{commit}/{file:.*}",
                web::get().to(Pictures::at_commit),
            )
            .route(
                "/repos/{owner}/{repo}/sources/{commit}/{language}",
                web::get().to(Sources::at_commit),
            )
            .route(
                "/repos/{owner}/{repo}/issues/{number}/picture",
                web::get().to(LinkedPictures::of_issue),
            )
            .route(
                "/tracker/issues/{key}/picture",
                web::get().to(LinkedPictures::of_ticket),
            )
            .route(
                "/tracker/calendar.ics",
                web::get().to(tracker::api::my_calendar),
            )
            .route(
                "/tracker/issues/{key}/calendar.ics",
                web::get().to(tracker::api::issue_calendar),
            );
        cfg.service(matrix::routes(tracker::api::files::Files::routes(scope)));
    }
}
