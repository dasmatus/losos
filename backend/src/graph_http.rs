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
mod tests {
    use super::*;
    use actix_web::test::TestRequest;

    fn refused(req: &TestRequestOf) -> u16 {
        let request = match req {
            TestRequestOf::Get(uri) => TestRequest::get().uri(uri),
            TestRequestOf::Post(kind) => TestRequest::post().insert_header(("content-type", *kind)),
        };
        Endpoint::asked(&request.to_http_request(), br#"{"query":"{ a }"}"#)
            .map_or_else(|why| Endpoint::refused(why).status().as_u16(), |_| 200)
    }

    enum TestRequestOf {
        Get(&'static str),
        Post(&'static str),
    }

    #[test]
    fn a_post_is_json_and_nothing_a_form_can_send() {
        assert_eq!(refused(&TestRequestOf::Post("application/json")), 200);
        let spelled = "application/json; charset=utf-8";
        assert_eq!(refused(&TestRequestOf::Post(spelled)), 200);
        for kind in ["text/plain", "application/x-www-form-urlencoded", ""] {
            assert_eq!(refused(&TestRequestOf::Post(kind)), 415, "{kind}");
        }
    }

    #[test]
    fn a_get_asks_in_its_query_string_and_writes_nothing() {
        assert_eq!(refused(&TestRequestOf::Get("/g?query=%7B%20a%20%7D")), 200);
        assert_eq!(refused(&TestRequestOf::Get("/g")), 400);
        let writes = "/g?query=mutation%20%7B%20a%20%7D";
        assert_eq!(refused(&TestRequestOf::Get(writes)), 405);
    }
}
