//! A push by someone who may only push to branches of their own.

use super::{Push, RefusedPush};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// What becomes of such a push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnPush {
    /// Every ref is under their prefix: git may have it.
    Allowed,
    /// The refusal in git's own shape, for a push whose refs could be read.
    Reported(Vec<u8>),
    /// The reason alone, for a body that is no push.
    Unread(String),
}

impl OwnPush {
    /// Judge the whole `body`, unzipped, of a push kept to `prefix`
    /// (`refs/heads/<login>/`).
    #[must_use]
    pub fn judge(body: &[u8], prefix: &str) -> OwnPush {
        let refs = Push::refs(body).filter(|refs| !refs.is_empty());
        let allowed = refs.as_ref().is_some_and(|refs| {
            refs.iter()
                .all(|name| name.starts_with(prefix) && name.len() > prefix.len())
        });
        if allowed {
            return OwnPush::Allowed;
        }
        let branch = prefix.trim_start_matches("refs/heads/");
        let reason = format!(
            "You may push only to branches under {branch} here: name yours {branch}<name>."
        );
        match refs {
            Some(refs) => OwnPush::Reported(RefusedPush::report(
                &refs,
                &Push::capabilities(body),
                &reason,
            )),
            None => OwnPush::Unread(reason),
        }
    }
}

#[cfg(test)]
mod tests;
