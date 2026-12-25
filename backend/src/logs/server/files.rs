//! The log as text: the script page's download and the few lines lososd
//! puts in a problem report.

use super::{Reader, Spare};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_logs::{Logs, Reply, Request};

/// The routes that answer with a file.
pub(super) struct Files;

impl Files {
    pub(super) async fn download(reader: web::Data<Reader>, req: HttpRequest) -> HttpResponse {
        Self::answer(&reader, &req, Logs::api_download).await
    }

    pub(super) async fn excerpt(reader: web::Data<Reader>, req: HttpRequest) -> HttpResponse {
        Self::answer(&reader, &req, Logs::excerpt).await
    }

    /// A route of the common reader, with its own check of who asks.
    async fn answer(
        reader: &web::Data<Reader>,
        req: &HttpRequest,
        route: fn(&Logs<Spare>, &Request) -> Reply,
    ) -> HttpResponse {
        let request = Reader::request_of(req);
        let reply = Reader::blocking(reader, move |reader| route(&reader.logs, &request));
        Self::sent(reply.await)
    }

    /// The lines as a file, for someone already let in.
    pub(super) async fn unchecked(reader: &web::Data<Reader>, req: &HttpRequest) -> HttpResponse {
        let query = req.query_string().to_string();
        let reply = Reader::blocking(reader, move |reader| reader.logs.download(&query));
        Self::sent(reply.await)
    }

    fn sent(reply: Result<Reply, String>) -> HttpResponse {
        reply.map_or_else(|why| Reader::broken(&why), Reader::respond)
    }
}
