//! How a file is committed: the client's own time, its preconditions and
//! the checksum it sent.

/// `if_match` is the `ETag` the client last saw, `if_none_match_any` is
/// `If-None-Match: *`; `mtime` is the client's own, else now.
#[derive(Default, Clone, Copy)]
pub(crate) struct Commit<'a> {
    pub(crate) mtime: Option<i64>,
    pub(crate) if_match: Option<&'a str>,
    pub(crate) if_none_match_any: bool,
    pub(crate) checksum: Option<&'a str>,
}
