//! Which calls the page may have relayed into a box.

/// The checks of a call's path and query.
pub(super) struct Relayed;

impl Relayed {
    /// A path under the box's `/api/` this relay will ask for: plain segments
    /// only, so the box's nginx and lososd see exactly the route the page named.
    pub(super) fn route(rest: &str) -> bool {
        // What the keeper asks holds password hashes; the page never gets them.
        !rest.is_empty()
            && !rest.starts_with("people/managed")
            && rest.len() <= 200
            && rest.split('/').all(|seg| {
                !seg.is_empty()
                    && seg != "."
                    && seg != ".."
                    && seg
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
            })
    }

    /// A query string this relay passes on: the URL-safe characters a page's
    /// search or filter needs, and nothing that could end the URL early.
    pub(super) fn query(query: &str) -> bool {
        query.len() <= 512
            && query.bytes().all(|b| {
                b.is_ascii_alphanumeric()
                    || matches!(
                        b,
                        b'-' | b'_'
                            | b'.'
                            | b'~'
                            | b'%'
                            | b'='
                            | b'&'
                            | b'+'
                            | b'!'
                            | b'*'
                            | b'('
                            | b')'
                            | b'\''
                    )
            })
    }
}
