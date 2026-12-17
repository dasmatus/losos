//! One file a commit writes: its path, its new bytes and the message.

/// `bytes` of `None` takes `path` away.
pub(crate) struct FileChange<'a> {
    pub(crate) path: &'a str,
    pub(crate) bytes: Option<&'a [u8]>,
    pub(crate) message: &'a str,
}
