//! Matrix room ids as the homeserver writes them.
//!
//! Up to room version 11 an id is `!opaque:server`. From version 12, which
//! Synapse now makes by default, it is `!` and the hash of the
//! room's first event, and names no server.

/// A well-formed room id, and the server it names when it names one.
pub(crate) struct RoomId<'a> {
    pub(crate) server: Option<&'a str>,
}

impl<'a> RoomId<'a> {
    pub(crate) fn parse(id: &'a str) -> Option<Self> {
        let rest = id.strip_prefix('!')?;
        if id.len() > 255 || !rest.bytes().all(|b| b.is_ascii_graphic() && b != b'/') {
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
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }
}

#[cfg(test)]
mod tests;
