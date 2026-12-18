//! What a served file is: its name, type, validators and disposition.

/// The file `serve_file` sends. `download` forces an attachment.
#[derive(Default)]
pub(crate) struct Served<'a> {
    pub(crate) name: &'a str,
    pub(crate) content_type: &'a str,
    pub(crate) etag: Option<&'a str>,
    pub(crate) mtime: i64,
    pub(crate) file_id: Option<String>,
    pub(crate) download: bool,
}
