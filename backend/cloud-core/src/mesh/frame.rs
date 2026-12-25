//! The frames of a link, and the documents carried in the binary ones, each
//! with the document's name in front.

use crate::collab::FileId;
use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A frame on the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    Text(String),
    Binary(Vec<u8>),
}

/// A y-sync message of one document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct DocFrame<'a> {
    name: &'a str,
    payload: &'a [u8],
}

impl<'a> DocFrame<'a> {
    /// A document's name on the link: the share and the file's id on the
    /// owner's box.
    #[must_use]
    pub fn name_of(share: &str, file: FileId) -> String {
        format!("{share}/{file}")
    }

    /// Whether the document called `name` is one of `share`'s.
    #[must_use]
    pub fn is_of(name: &str, share: &str) -> bool {
        name.strip_prefix(share)
            .is_some_and(|rest| rest.starts_with('/'))
    }

    /// The message as a frame: the name's length, the name, the message.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(1 + self.name.len() + self.payload.len());
        out.push(u8::try_from(self.name.len()).unwrap_or(u8::MAX));
        out.extend_from_slice(self.name.as_bytes());
        out.extend_from_slice(self.payload);
        out
    }

    /// The message in a frame, or `None` when it names no document.
    #[must_use]
    pub fn decode(frame: &'a [u8]) -> Option<Self> {
        let length = usize::from(*frame.first()?);
        let name = core::str::from_utf8(frame.get(1..=length)?).ok()?;
        Some(DocFrame {
            name,
            payload: &frame[1 + length..],
        })
    }
}

/// Messages for documents this side asked to open and has not attached yet,
/// by name: the other box starts sending before its answer arrives.
#[derive(Debug, Default)]
pub struct Early {
    held: BTreeMap<String, Vec<Vec<u8>>>,
}

impl Early {
    /// Hold messages for `name` from now on.
    pub fn expect(&mut self, name: &str) {
        self.held.entry(name.to_owned()).or_default();
    }

    /// Keep a message, if its document is expected and fewer than 64 are
    /// held for it.
    pub fn hold(&mut self, message: DocFrame<'_>) {
        if let Some(held) = self.held.get_mut(message.name) {
            if held.len() < 64 {
                held.push(message.payload.to_vec());
            }
        }
    }

    /// Stop holding for `name`; what was held, in order.
    pub fn take(&mut self, name: &str) -> Vec<Vec<u8>> {
        self.held.remove(name).unwrap_or_default()
    }

    /// Forget everything.
    pub fn clear(&mut self) {
        self.held.clear();
    }
}
