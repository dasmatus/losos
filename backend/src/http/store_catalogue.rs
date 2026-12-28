//! The Store's three catalogues over HTTP. Each answers at once with what
//! the box keeps; `refreshing` says that asking again soon shows more.
//! `?again=1` reads a source that failed once more.

use crate::http::reply::Reply;
use std::collections::BTreeMap;
use std::future::Ready;

use actix_web::{web, Handler, HttpRequest, HttpResponse};

use super::{Api, Guard};
use crate::losos::Losos;
use crate::store::{Catalogue, Look};

/// The query of a catalogue request.
pub(super) struct StoreCatalogue(BTreeMap<String, String>);

impl StoreCatalogue {
    /// The handler that answers with one of the lists below.
    pub(super) fn answer(
        list: fn(&web::Data<Api>, &HttpRequest) -> Ready<HttpResponse>,
    ) -> impl Handler<(web::Data<Api>, HttpRequest), Output = HttpResponse> {
        move |api: web::Data<Api>, req: HttpRequest| async move { list(&api, &req).await }
    }

    fn asked(req: &HttpRequest) -> Self {
        Self(
            web::Query::<BTreeMap<String, String>>::from_query(req.query_string())
                .map_or_default(web::Query::into_inner),
        )
    }

    fn look(&self) -> Look {
        if self.0.contains_key("again") {
            Look::Again
        } else {
            Look::Now
        }
    }

    /// `GET /api/store/mcps`, with whether add-ons may run here now.
    pub(super) fn mcps(api: &web::Data<Api>, req: &HttpRequest) -> Ready<HttpResponse> {
        let look = Self::asked(req).look();
        Guard::guarded(api, req, "/api/store/mcps", false, || {
            Reply::run(api, |losos| {
                let mut list = Catalogue::mcps(losos, look);
                list.set_gate(Some(losos.connection_gate().view()));
                Reply::store_value(Ok(list))
            })
        })
    }

    /// `GET /api/store/services`, an administrator's catalogue
    /// (sections.json keeps it admin-only).
    pub(super) fn services(api: &web::Data<Api>, req: &HttpRequest) -> Ready<HttpResponse> {
        let look = Self::asked(req).look();
        Guard::guarded(api, req, "/api/store/services", false, || {
            Reply::run(api, |losos| {
                Reply::store_value(Catalogue::services_with_accounts(losos, look))
            })
        })
    }

    /// `GET /api/store/skills`; `?sources=owner/repo[/subpath][#ref],…` adds
    /// repositories, each checked before it becomes a URL.
    pub(super) fn skills(api: &web::Data<Api>, req: &HttpRequest) -> Ready<HttpResponse> {
        let asked = Self::asked(req);
        let added = asked.0.get("sources").map_or("", String::as_str);
        Guard::guarded(api, req, "/api/store/skills", false, || {
            Reply::run(api, |losos| {
                Reply::store_value(Ok(Catalogue::skills(losos, added, asked.look())))
            })
        })
    }
}
