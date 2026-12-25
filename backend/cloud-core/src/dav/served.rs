//! What a served file is: its name, type, validators and disposition.

use alloc::string::String;

/// The file a download sends. `download` forces an attachment.
#[derive(Debug, Default)]
pub struct Served<'a> {
    pub name: &'a str,
    pub content_type: &'a str,
    pub etag: Option<&'a str>,
    pub mtime: i64,
    pub file_id: Option<String>,
    pub download: bool,
}
