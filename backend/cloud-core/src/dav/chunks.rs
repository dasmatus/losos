//! A chunked upload's pieces: their order, and what is listed of them.

use crate::util::Href;
use crate::xml::{Namespace, Response};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The pieces of one upload.
pub struct Chunks;

impl Chunks {
    /// Whether a file of the upload's folder is a piece; the dot files
    /// are the box's notes.
    #[must_use]
    pub fn is_chunk(name: &str) -> bool {
        !name.starts_with('.')
    }

    fn number(name: &str) -> u64 {
        name.split('-')
            .next()
            .and_then(|number| number.parse().ok())
            .unwrap_or(u64::MAX)
    }

    /// Chunk names in the order they are joined: by number where they are
    /// numbers (`1` to `10000`, or older zero-padded offsets), else by name.
    pub fn order(names: &mut [String]) {
        names.sort_by(|left, right| {
            Self::number(left)
                .cmp(&Self::number(right))
                .then_with(|| left.cmp(right))
        });
    }

    /// Whether the chunks hold what the client said they would.
    ///
    /// # Errors
    /// How many bytes there are and should be, in words.
    pub fn check(total: Option<u64>, held: u64) -> Result<(), String> {
        match total {
            Some(total) if total != held => {
                Err(format!("the chunks hold {held} bytes, not {total}"))
            }
            _ => Ok(()),
        }
    }

    /// The transfer below `base`, and the chunks it holds so far.
    #[must_use]
    pub fn listing(base: &str, transfer: &str, chunks: &[(String, u64)]) -> Vec<Response> {
        let folder = format!("{base}/{}/", Href::encode(transfer));
        let mut out = Vec::with_capacity(chunks.len() + 1);
        out.push(Response::collection(folder.clone()));
        for (name, size) in chunks {
            let mut response = Response::new(format!("{folder}{}", Href::encode(name)));
            let mut put = |local: &str, value: String| {
                response.put(Namespace::Dav.name(local), Some(value));
            };
            put("resourcetype", String::new());
            put("getcontentlength", size.to_string());
            out.push(response);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_join_in_number_order() {
        let mut names: Vec<String> = ["10", "2", "x", "1", "00000000000-5", "a"]
            .map(String::from)
            .to_vec();
        Chunks::order(&mut names);
        assert_eq!(names, ["00000000000-5", "1", "2", "10", "a", "x"]);
        assert!(!Chunks::is_chunk(".destination"));
    }

    #[test]
    fn a_short_upload_is_said_in_bytes() {
        assert_eq!(Chunks::check(None, 3), Ok(()));
        assert_eq!(Chunks::check(Some(3), 3), Ok(()));
        assert_eq!(
            Chunks::check(Some(4), 3),
            Err("the chunks hold 3 bytes, not 4".into())
        );
    }

    #[test]
    fn a_transfer_lists_its_chunks() {
        let out = Chunks::listing("/u/eva", "a b", &[("1".into(), 5)]);
        assert_eq!(out[0].href, "/u/eva/a%20b/");
        assert_eq!(out[1].href, "/u/eva/a%20b/1");
        assert_eq!(out[1].found[1].1, "5");
    }
}
