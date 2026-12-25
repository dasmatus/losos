//! The pull request a route names, and who asks about it.

use super::Pulls;
use crate::forge::api::{find_repo, need_person, need_scope, seen_by_nobody, Answer};
use crate::forge::auth::Caller;
use crate::forge::db::{Issue, Permission, Repo, User};
use crate::forge::fail::Fail;
use crate::forge::server::{self, State};
use actix_web::{HttpRequest, HttpResponse};
use losos_forge_core::pulls::Rights;

/// It, its repository, the caller and what they may do there.
pub(super) struct Asked<'a> {
    pub(super) state: &'a State,
    pub(super) repo: Repo,
    pub(super) pull: Issue,
    pub(super) caller: Caller,
    pub(super) permission: Permission,
}

impl<'a> Asked<'a> {
    /// The caller, and the repository `owner`/`name` with what they may do
    /// in it. A token needs `scope`, and to write its `write:` half.
    pub(super) fn repository(
        req: &HttpRequest,
        state: &State,
        scope: &str,
        write: bool,
        (owner, name): (&str, &str),
    ) -> Result<(Caller, Repo, Permission), Fail> {
        let caller = server::caller(req, state)?;
        seen_by_nobody(state, &caller)?;
        need_scope(&caller, scope, write)?;
        if write {
            need_person(&caller)?;
        }
        let (repo, permission) = find_repo(state, &caller, owner, name)?;
        Ok((caller, repo, permission))
    }

    /// The pull request `owner`/`name`#`number`.
    pub(super) fn find(
        req: &HttpRequest,
        state: &'a State,
        (owner, name, number): (&str, &str, i64),
        write: bool,
    ) -> Result<Asked<'a>, Fail> {
        let caller = server::caller(req, state)?;
        seen_by_nobody(state, &caller)?;
        need_scope(&caller, "issue", write)?;
        let (repo, permission) = find_repo(state, &caller, owner, name)?;
        let pull = state
            .store
            .issue(repo.id, number)?
            .filter(|issue| issue.is_pull)
            .ok_or_else(|| Fail::not_found("pull request"))?;
        Ok(Asked {
            state,
            repo,
            pull,
            caller,
            permission,
        })
    }

    pub(super) fn person(&self) -> Result<&User, Fail> {
        need_person(&self.caller)
    }

    pub(super) fn rights<'p>(&self, person: &'p User) -> Rights<'p> {
        Rights {
            login: &person.login,
            permission: self.permission,
        }
    }

    pub(super) fn pulls(&self) -> Pulls<'_> {
        Pulls {
            state: self.state,
            repo: &self.repo,
        }
    }

    /// The pull request as it is now, after a change.
    pub(super) fn again(&self) -> Result<Issue, Fail> {
        self.state
            .store
            .issue(self.repo.id, self.pull.number)?
            .ok_or_else(|| Fail::not_found("pull request"))
    }

    /// The answer that shows `pull` to the caller.
    pub(super) fn shown(&self, pull: &Issue) -> Answer {
        let page = self.pulls().json(pull, self.permission)?;
        Ok(HttpResponse::Ok().json(page))
    }
}
