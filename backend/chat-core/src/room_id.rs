//! Matrix room ids as the homeserver writes them.
//!
//! Up to room version 11 an id is `!opaque:server`. From version 12, which
//! Synapse now makes by default, it is `!` and the hash of the
//! room's first event, and names no server.

/// A well-formed room id, and the server it names when it names one.
#[derive(losos_fields::Fields)]
#[fields(get, edit)]
pub struct RoomId<'a> {
    /// The server named after the colon, up to room version 11.
    server: Option<&'a str>,
}

impl<'a> RoomId<'a> {
    /// The id read, or `None` for anything else.
    #[must_use]
    pub fn parse(id: &'a str) -> Option<Self> {
        let rest = id.strip_prefix('!')?;
        if id.len() > 255
            || !rest
                .bytes()
                .all(|byte| byte.is_ascii_graphic() && byte != b'/')
        {
            return None;
        }
        match rest.split_once(':') {
            Some((_, server)) => Some(Self {
                server: Some(server),
            }),
            None => Self::is_hash(rest).then_some(Self { server: None }),
        }
    }

    /// A SHA-256 in base64url without padding.
    fn is_hash(text: &str) -> bool {
        text.len() == 43
            && text
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    }
}

#[cfg(test)]
mod tests;
