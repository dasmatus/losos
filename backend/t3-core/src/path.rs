//! The absolute path of a file, as both ends name it.

use alloc::string::String;
use alloc::vec::Vec;

use crate::{Broken, Limit};

/// An absolute path without `.`, `..`, empty parts or a slash at its end. It
/// is the same on the edge and in the machine. Not always UTF-8.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FilePath(Vec<u8>);

impl FilePath {
    /// Take a path as it was sent.
    ///
    /// # Errors
    /// It is not absolute, too long, or could name another place.
    pub fn new(path: impl Into<Vec<u8>>) -> Result<Self, Broken> {
        let path = path.into();
        if path.len() > Limit::Path.bytes() {
            return Err(Broken::TooLong);
        }
        let clean = path.first() == Some(&b'/')
            && !path.contains(&0)
            && path[1..]
                .split(|byte| *byte == b'/')
                .all(|part| !matches!(part, b"" | b"." | b".."));
        if clean {
            Ok(Self(path))
        } else {
            Err(Broken::Outside(String::from_utf8_lossy(&path).into_owned()))
        }
    }

    /// The path of `name` in this folder.
    ///
    /// # Errors
    /// The name is not one, or the path grows too long.
    pub fn child(&self, name: &[u8]) -> Result<Self, Broken> {
        let mut path = self.0.clone();
        path.push(b'/');
        path.extend_from_slice(name);
        Self::new(path)
    }

    /// The bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// The parts between the slashes.
    pub fn parts(&self) -> impl DoubleEndedIterator<Item = &[u8]> {
        self.0[1..].split(|byte| *byte == b'/')
    }

    /// The last part.
    #[must_use]
    pub fn name(&self) -> &[u8] {
        self.parts().next_back().unwrap_or_default()
    }

    /// The folder this is in, unless it is right below the root.
    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        let end = self.0.iter().rposition(|byte| *byte == b'/')?;
        (end > 0).then(|| Self(self.0[..end].to_vec()))
    }

    /// What follows this folder in `other`, when `other` lies in it.
    #[must_use]
    pub fn within<'path>(&self, other: &'path Self) -> Option<&'path [u8]> {
        other.0.strip_prefix(self.0.as_slice())?.strip_prefix(b"/")
    }

    /// The path for a person, or for a message of JSON.
    #[must_use]
    pub fn shown(&self) -> String {
        String::from_utf8_lossy(&self.0).into_owned()
    }
}
