//! How a file is committed: the client's own time, its preconditions and
//! the checksum it sent.

/// `if_match` is the `ETag` the client last saw, `if_none_match_any` is
/// `If-None-Match: *`; `mtime` is the client's own, else now.
#[derive(Debug, Default, Clone, Copy)]
pub struct Commit<'a> {
    pub mtime: Option<i64>,
    pub if_match: Option<&'a str>,
    pub if_none_match_any: bool,
    pub checksum: Option<&'a str>,
}
