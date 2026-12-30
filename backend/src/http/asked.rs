//! Reading a request's query.

use actix_web::{web, HttpRequest};

/// Reading a request's query.
pub(in crate::http) struct Asked;

impl Asked {
    /// The query's own parameter, as `Q` asks.
    pub(in crate::http) fn query_of(req: &HttpRequest, name: &str) -> Option<String> {
        web::Query::<std::collections::HashMap<String, String>>::from_query(req.query_string())
            .ok()
            .map(actix_web::web::Query::into_inner)
            .and_then(|params| params.get(name).cloned())
    }

    pub(in crate::http) fn query_map(
        req: &HttpRequest,
    ) -> std::collections::HashMap<String, String> {
        web::Query::<std::collections::HashMap<String, String>>::from_query(req.query_string())
            .map_or_default(web::Query::into_inner)
    }
}
