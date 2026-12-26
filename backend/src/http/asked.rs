//! Reading a field out of a request's body, query or path.

use actix_web::{web, HttpRequest};

/// Reading a field out of a request's body, query or path.
pub(in crate::http) struct Asked;

impl Asked {
    /// The `name` in a request body.
    pub(in crate::http) fn named(body: &[u8]) -> Option<(String, serde_json::Value)> {
        let doc = serde_json::from_slice::<serde_json::Value>(body).ok()?;
        let name = doc.get("name")?.as_str()?.trim().to_string();
        Some((name, doc))
    }

    pub(in crate::http) fn field_u64(doc: &serde_json::Value, key: &str) -> Option<u64> {
        doc.get(key).and_then(serde_json::Value::as_u64)
    }

    pub(in crate::http) fn field_str(doc: &serde_json::Value, key: &str) -> Option<String> {
        doc.get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    }

    /// A whole number of USDC base units, as a JSON number or decimal text.
    pub(in crate::http) fn field_units(doc: &serde_json::Value, key: &str) -> Option<u64> {
        let v = doc.get(key)?;
        v.as_u64()
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
    }

    /// The order ID in the edge's answer about a Binance order, when it is one.
    pub(in crate::http) fn order_id_of(order: &serde_json::Value) -> Option<&str> {
        order
            .get("order_id")
            .and_then(serde_json::Value::as_str)
            .filter(|id| {
                id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            })
    }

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

    /// RFC 5987 percent-encoding for a `filename*` parameter.
    pub(in crate::http) fn percent(text: &str) -> String {
        text.bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    char::from(b).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect()
    }
}
