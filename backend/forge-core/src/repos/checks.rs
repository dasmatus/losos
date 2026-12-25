//! The checks on a commit, as they are asked for, set and shown.

use crate::access::{Caller, Refusal};
use crate::paths::CommitId;
use crate::records::Permission;
use crate::status::{NewStatus, Status};
use serde_json::{json, Value};

pub struct Checks;

impl Checks {
    /// The commit they are on.
    ///
    /// # Errors
    /// 422 for anything but a whole id.
    pub fn commit(sha: &str) -> Result<(), Refusal> {
        if CommitId::is_sha1(sha) {
            Ok(())
        } else {
            Err(Refusal::bad("A commit is 40 hex characters."))
        }
    }

    /// Whether someone with `permission` may set `status` on the commit.
    ///
    /// # Errors
    /// 403 without push access, then 422 for the commit or the status.
    pub fn settable(permission: Permission, sha: &str, status: &NewStatus) -> Result<(), Refusal> {
        if permission < Permission::Write {
            return Err(Refusal::forbidden(
                "Only people who may push to the repository may set a check.",
            ));
        }
        Self::commit(sha)?;
        status.fault().map_or(Ok(()), |why| Err(Refusal::bad(why)))
    }

    /// The name a check is set under: the account's, or `admin` for the
    /// admin token.
    #[must_use]
    pub fn creator(caller: &Caller) -> &str {
        caller.user().map_or("admin", |user| user.login().as_str())
    }

    /// Every check on a commit and the state they add up to.
    #[must_use]
    pub fn json(statuses: &[Status]) -> Value {
        json!({
            "state": Status::combined(statuses),
            "statuses": statuses,
        })
    }
}

#[cfg(test)]
mod tests;
