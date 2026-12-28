use super::HttpRequest;

/// What a request says about who sent it.
pub struct Requests;

impl Requests {
    pub(super) fn header<'a>(req: &'a HttpRequest, name: &str) -> &'a str {
        req.headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map_or("", str::trim)
    }
}
