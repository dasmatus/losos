//! What a served file is: its name, type, validators and disposition.

use alloc::string::String;

/// The file a download sends. `download` forces an attachment.
#[derive(Debug, Default, losos_fields::Fields)]
#[fields(with, parts, build)]
pub struct Served<'a> {
    name: &'a str,
    content_type: &'a str,
    etag: Option<&'a str>,
    mtime: i64,
    file_id: Option<String>,
    download: bool,
}
