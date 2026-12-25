//! What a request asks of the uploads (`/remote.php/dav/uploads/`).

/// One request below a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadAsk<'a> {
    /// Start the transfer.
    Start,
    /// Keep one chunk.
    Chunk(&'a str),
    /// List what is here so far.
    List,
    /// Join the chunks into the file.
    Finish,
    /// Forget the transfer.
    Cancel,
    Options,
    Refused,
}

impl<'a> UploadAsk<'a> {
    /// The transfer a path below the uploads is in.
    #[must_use]
    pub fn transfer(rest: &str) -> Option<&str> {
        rest.split('/').next().filter(|name| !name.is_empty())
    }

    #[must_use]
    pub fn of(method: &str, rest: &'a str) -> UploadAsk<'a> {
        let chunk = rest.split_once('/').map(|(_, chunk)| chunk);
        match (method, chunk) {
            ("MKCOL", None) => UploadAsk::Start,
            ("PUT", Some(name)) if !name.contains('/') && !name.starts_with('.') => {
                UploadAsk::Chunk(name)
            }
            ("PROPFIND", None) => UploadAsk::List,
            ("MOVE", Some(".file")) => UploadAsk::Finish,
            ("DELETE", None) => UploadAsk::Cancel,
            ("OPTIONS", _) => UploadAsk::Options,
            _ => UploadAsk::Refused,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunk_is_one_plain_name() {
        assert_eq!(UploadAsk::of("PUT", "t/1"), UploadAsk::Chunk("1"));
        assert_eq!(UploadAsk::of("PUT", "t/.file"), UploadAsk::Refused);
        assert_eq!(UploadAsk::of("PUT", "t/a/b"), UploadAsk::Refused);
        assert_eq!(UploadAsk::of("PUT", "t"), UploadAsk::Refused);
        assert_eq!(UploadAsk::of("MOVE", "t/.file"), UploadAsk::Finish);
        assert_eq!(UploadAsk::transfer("t/1"), Some("t"));
        assert_eq!(UploadAsk::transfer("/1"), None);
    }
}
