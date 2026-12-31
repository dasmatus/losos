//! The code of a repository at one commit, for a language server in the
//! reader's browser: a `.tar.gz` of the files that server reads and no
//! others.

use super::api::{find_repo, need_scope, seen_by_nobody, Answer};
use super::gitcmd::Git;
use super::server::{self, Fail, State};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_code_hints_core::Speaks;
use losos_forge_core::paths::CommitId;
use std::path::Path;

/// The most code a browser is given, in bytes as they are unpacked.
enum Most {
    Bytes = 64 << 20,
}

pub(super) struct Sources;

impl Sources {
    /// `GET …/sources/{commit}/{language}`, for whoever may read the
    /// repository. The commit is given in full, so the answer never changes.
    pub(super) async fn at_commit(
        req: HttpRequest,
        path: web::Path<(String, String, String, String)>,
        state: web::Data<State>,
    ) -> Answer {
        let (owner, name, commit, language) = path.into_inner();
        let caller = server::caller(&req, &state)?;
        seen_by_nobody(&state, &caller)?;
        need_scope(&caller, "repository", false)?;
        let (repo, _) = find_repo(&state, &caller, &owner, &name)?;
        let speaks = Speaks::read(&language).ok_or_else(|| Fail::not_found("language"))?;
        if !CommitId::is_full(&commit) {
            return Err(Fail::not_found("commit"));
        }
        let dir = state.config().repo_path(repo.owner(), repo.name());
        let packed = web::block(move || Self::pack(state.git(), &dir, &commit, speaks)).await;
        let packed = packed.map_err(|error| Fail::from(anyhow::anyhow!("{error}")))??;
        Ok(HttpResponse::Ok()
            .content_type("application/gzip")
            .insert_header(("X-Content-Type-Options", "nosniff"))
            .insert_header(("Cache-Control", "private, max-age=3600"))
            .body(packed))
    }

    /// Git refuses a pattern that no file has, so only those are named that
    /// one does.
    fn pack(git: &Git, dir: &Path, commit: &str, speaks: Speaks) -> Result<Vec<u8>, Fail> {
        let files = git
            .files(dir, commit)
            .map_err(|_| Fail::not_found("commit"))?;
        let read = || files.iter().filter(|(path, _, _)| speaks.reads(path));
        if read().map(|(_, _, size)| size).sum::<i64>() > Most::Bytes as i64 {
            return Err(Fail::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "this repository has more code than a browser can read",
            ));
        }
        let has = |pattern: &&&str| read().any(|(path, _, _)| Speaks::is_named(path, pattern));
        let named: Vec<String> = speaks
            .names()
            .iter()
            .filter(has)
            .map(|pattern| format!(":(glob)**/{pattern}"))
            .collect();
        if named.is_empty() {
            return Err(Fail::not_found("code in this language"));
        }
        Ok(git.archive(dir, commit, &named)?)
    }
}

#[cfg(test)]
mod tests;
