use super::HttpRequest;

/// The headers nginx sets on every request it sends here.
#[derive(Clone, Copy)]
pub enum Header {
    User,
    Name,
    Groups,
}

impl Header {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Header::User => "x-losos-forum-user",
            Header::Name => "x-losos-forum-name",
            Header::Groups => "x-losos-forum-groups",
        }
    }
}

/// What a request says about who sent it.
pub struct Requests;

impl Requests {
    pub(super) fn header<'a>(req: &'a HttpRequest, name: &str) -> &'a str {
        req.headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map_or("", str::trim)
    }

    /// A sign-in name: what LosOS Login and the people file allow.
    pub(super) fn name_ok(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= 64
            && name.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
            })
            && name.as_bytes()[0].is_ascii_lowercase()
    }
}
