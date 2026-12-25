//! A service's GraphQL endpoint over actix-web: the request read from a
//! POST's JSON body or a GET's query string, and the answer. The service
//! brings its schema, its routes and its sign-in, and refuses a caller it
//! does not know before it comes here.

use actix_web::http::{header, Method, StatusCode};
use actix_web::{HttpMessage, HttpRequest, HttpResponse, HttpResponseBuilder};
use losos_graph::{Asked, Carrier, Refused, Schema};

/// The endpoint's two halves.
pub struct Endpoint;

impl Endpoint {
    /// What `req` asks. A GET only reads, and a POST is `application/json`,
    /// which a form on another site cannot send.
    /// # Errors
    /// Why it is no request; [`Endpoint::refused`] says so over HTTP.
    pub fn asked(req: &HttpRequest, body: &[u8]) -> Result<Asked, Refused> {
        if req.method() != Method::GET {
            return Asked::from_post(Some(req.content_type()), body);
        }
        let query = req.query_string().as_bytes();
        let pairs = url::form_urlencoded::parse(query).into_owned();
        Asked::from_pairs(pairs).and_then(Asked::read_only)
    }

    /// The answer to what is no request.
    #[must_use]
    pub fn refused(why: Refused) -> HttpResponse {
        let status = StatusCode::from_u16(why.status()).unwrap_or(StatusCode::BAD_REQUEST);
        Self::refusal(status, &why.to_string())
    }

    /// Runs `asked`. The status is 200 whatever its fields answered: each
    /// refusal is in `errors`, with its own status.
    pub async fn answer(schema: &Schema, asked: Asked, carrier: Box<dyn Carrier>) -> HttpResponse {
        let response = schema.run(asked, carrier).await;
        Self::unstored(StatusCode::OK).json(response)
    }

    /// A request refused as a whole.
    #[must_use]
    pub fn refusal(status: StatusCode, error: &str) -> HttpResponse {
        Self::unstored(status).json(serde_json::json!({ "error": error }))
    }

    fn unstored(status: StatusCode) -> HttpResponseBuilder {
        let mut builder = HttpResponse::build(status);
        builder
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .insert_header((header::X_CONTENT_TYPE_OPTIONS, "nosniff"));
        builder
    }
}

#[cfg(test)]
mod tests;
