//! The token a computer joined to the box reads the people list with, and
//! the few routes it opens.

use alloc::format;
use alloc::string::String;

use crate::hex::Hex;
use crate::random::{NoRandom, Random};

/// A route a joined computer may call with its token. The token is nobody:
/// it opens these and nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryRoute {
    /// The people list.
    People,
    /// Asking for one of the computer's own Mesh CI jobs.
    JobsClaim,
    /// Reporting on it.
    JobsReport,
}

impl DirectoryRoute {
    /// Its path.
    #[must_use]
    pub const fn path(self) -> &'static str {
        match self {
            Self::People => "/api/directory/people",
            Self::JobsClaim => "/api/directory/jobs/claim",
            Self::JobsReport => "/api/directory/jobs/report",
        }
    }

    const fn method(self) -> &'static str {
        match self {
            Self::People => "GET",
            Self::JobsClaim | Self::JobsReport => "POST",
        }
    }

    /// Whether a directory token may make this call.
    #[must_use]
    pub fn allows(method: &str, path: &str) -> bool {
        [Self::People, Self::JobsClaim, Self::JobsReport]
            .iter()
            .any(|route| method.eq_ignore_ascii_case(route.method()) && path == route.path())
    }
}

/// `losos_dir_<id>_<secret>`. Only its SHA-256 is kept.
#[derive(Debug, Clone, Copy)]
pub struct DirectoryToken;

impl DirectoryToken {
    const fn prefix() -> &'static str {
        "losos_dir_"
    }

    const fn id_digits() -> usize {
        8
    }

    const fn secret_digits() -> usize {
        40
    }

    /// A random id for a computer.
    pub(crate) fn fresh_id(random: &impl Random) -> Result<String, NoRandom> {
        Hex::random(random, Self::id_digits())
    }

    /// A new token for the computer `id`.
    pub(crate) fn fresh(id: &str, random: &impl Random) -> Result<String, NoRandom> {
        let secret = Hex::random(random, Self::secret_digits())?;
        Ok(format!("{}{id}_{secret}", Self::prefix()))
    }

    /// The id part of a well-formed token.
    #[must_use]
    pub fn id(token: &str) -> Option<&str> {
        let (id, secret) = token.strip_prefix(Self::prefix())?.split_once('_')?;
        let is_hex = |text: &str, digits: usize| {
            text.len() == digits
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        };
        (is_hex(id, Self::id_digits()) && is_hex(secret, Self::secret_digits())).then_some(id)
    }

    /// Whether `token` has a directory token's prefix. That alone decides
    /// who is asked about it: no other credential starts so, and a misshapen
    /// one is refused instead of being tried as something else.
    #[must_use]
    pub fn is_one(token: &str) -> bool {
        token.starts_with(Self::prefix())
    }
}
