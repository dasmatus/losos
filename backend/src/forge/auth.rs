//! Who is calling: a request's credentials looked up in the records, and
//! what the records let that caller do. The rules are
//! [`losos_forge_core::access`].

use super::db::{Permission, Repo, Store};
use losos_forge_core::access::{Credential, TokenHash};

pub use losos_forge_core::access::{Caller, Refused, Who};

impl Store {
    /// What `caller` may do in `repo`, before the token's scopes.
    pub(crate) fn permission_of(&self, caller: &Caller, repo: &Repo) -> anyhow::Result<Permission> {
        let shared = match caller.share_of(repo) {
            Some(user_id) => self.collaborator(repo.id(), user_id)?,
            None => Permission::None,
        };
        Ok(caller.permission(repo, shared))
    }

    /// What `caller` may do in `repo` with the code (clone, push,
    /// settings), the token's scopes applied.
    pub(crate) fn access_of(&self, caller: &Caller, repo: &Repo) -> anyhow::Result<Permission> {
        Ok(caller.repo_access(self.permission_of(caller, repo)?))
    }
}

/// Turn what a request carries into a caller.
///
/// `header_user` is the name nginx passed, believed only when `trusted`
/// (the request came in on the socket only nginx opens). `admin_hash` is
/// the hash of the admin token. `act_as` is `X-Losos-As`, which only the
/// administrator may use, to act as a person.
pub(crate) fn resolve(
    store: &Store,
    admin_hash: &str,
    trusted: bool,
    header_user: Option<(&str, &str, &str)>,
    authorization: Option<&str>,
    act_as: Option<&str>,
) -> anyhow::Result<Result<Caller, Refused>> {
    if let Some(credential) = authorization.and_then(Credential::parse) {
        for value in credential.candidates() {
            if TokenHash::matches(&super::db::token_hash(value), admin_hash) {
                return Ok(Ok(match act_as.filter(|s| !s.is_empty()) {
                    Some(login) => match store.user(login)? {
                        Some(u) => Caller::person(u),
                        None => return Ok(Err(Refused::BadName(format!("no account {login}")))),
                    },
                    None => Caller::admin(),
                }));
            }
            if let Some((user, token)) = store.token_owner(value)? {
                return Ok(Ok(Caller::with_token(user, &token)));
            }
        }
        // A Basic header that is not a token is a person typing a password
        // where a token belongs; a header nginx vouched for still names them.
        if !trusted || header_user.is_none() {
            return Ok(Err(Refused::BadCredentials));
        }
    }
    if trusted {
        if let Some((login, name, email)) = header_user.filter(|(l, _, _)| !l.is_empty()) {
            return Ok(match store.ensure_user(login, name, email) {
                Ok(u) => Ok(Caller::person(u)),
                Err(e) => Err(Refused::BadName(e.to_string())),
            });
        }
    }
    Ok(Ok(Caller::nobody()))
}

#[cfg(test)]
mod tests;
