//! How a file is committed: the client's own time, its preconditions and
//! the checksum it sent.

/// `if_match` is the `ETag` the client last saw, `if_none_match_any` is
/// `If-None-Match: *`; `mtime` is the client's own, else now.
#[derive(Debug, Default, Clone, Copy, losos_fields::Fields)]
#[fields(with, parts, build)]
pub struct Commit<'a> {
    mtime: Option<i64>,
    if_match: Option<&'a str>,
    if_none_match_any: bool,
    checksum: Option<&'a str>,
}
