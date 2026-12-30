//! The bytes of a picture kept in a repository or its wiki, for an `<img>`.
//! Raster images only, and a policy that lets nothing run, so an address
//! here opened on its own is a picture and never a page.

use super::api::{find_repo, need_scope, seen_by_nobody, Answer};
use super::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::access::Hex;
use losos_forge_core::paths::{CommitId, RepoPath};
use losos_forge_core::wiki::Picture;
use std::path::Path;

pub(super) mod linked;

/// One such picture, read.
#[derive(Clone)]
pub(super) struct Pictures {
    mime: &'static str,
    /// What tells this picture from another at the same address.
    tag: String,
    bytes: web::Bytes,
}

impl Pictures {
    /// The picture `file` of a repository at a commit, for whoever may read
    /// the repository. The commit is given in full: a branch may move.
    pub(super) async fn at_commit(
        req: HttpRequest,
        path: web::Path<(String, String, String, String)>,
        state: web::Data<State>,
    ) -> Answer {
        let (owner, name, commit, file) = path.into_inner();
        let caller = server::caller(&req, &state)?;
        seen_by_nobody(&state, &caller)?;
        need_scope(&caller, "repository", false)?;
        let (repo, _) = find_repo(&state, &caller, &owner, &name)?;
        if !CommitId::is_full(&commit) {
            return Err(Fail::not_found("commit"));
        }
        let dir = state.config().repo_path(repo.owner(), repo.name());
        let read = web::block(move || Self::read(&state, &dir, &commit, &file)).await;
        Self::answer(read.map_err(|error| Fail::from(anyhow::anyhow!("{error}")))??)
    }

    /// The picture `file` of `commit`, or `None` when there is none, it is
    /// no raster picture or it is too large.
    pub(super) fn read(
        state: &State,
        dir: &Path,
        commit: &str,
        file: &str,
    ) -> anyhow::Result<Option<Pictures>> {
        let Some(file) = RepoPath::clean(file) else {
            return Ok(None);
        };
        let Some(mime) = Picture::content_type(&file) else {
            return Ok(None);
        };
        let most = Picture::most_bytes();
        let entries = state.git().ls_tree(dir, commit, &file)?;
        let entry = entries
            .iter()
            .find(|entry| *entry.path() == file && entry.kind() == "blob")
            .filter(|entry| {
                let size = entry.size().and_then(|size| usize::try_from(size).ok());
                size.is_some_and(|size| size <= most)
            });
        let Some(entry) = entry else {
            return Ok(None);
        };
        let (bytes, _) = state.git().blob(dir, entry.oid(), most)?;
        Ok(Some(Pictures {
            mime,
            tag: entry.oid().clone(),
            bytes: bytes.into(),
        }))
    }

    /// A picture that is in no repository.
    fn of_bytes(mime: &'static str, bytes: &[u8]) -> Pictures {
        let digest = ring::digest::digest(&ring::digest::SHA256, bytes);
        Pictures {
            mime,
            tag: Hex::of(digest.as_ref()),
            bytes: web::Bytes::copy_from_slice(bytes),
        }
    }

    pub(super) fn answer(found: Option<Pictures>) -> Answer {
        let found = found.ok_or_else(|| Fail::not_found("picture"))?;
        Ok(HttpResponse::Ok()
            .content_type(found.mime)
            .insert_header(("X-Content-Type-Options", "nosniff"))
            .insert_header(("Content-Security-Policy", "default-src 'none'; sandbox"))
            .insert_header(("Cache-Control", "private, no-cache"))
            .insert_header(("ETag", format!("\"{}\"", found.tag)))
            .body(found.bytes))
    }
}

#[cfg(test)]
mod tests;
