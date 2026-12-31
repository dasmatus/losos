//! Deleting a repository: its rows, its folders and its wiki's.

use super::{find_repo, need_scope, Answer};
use crate::forge::server::{self, State};
use crate::forge::store::Stores;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::repos::Managing;
use std::path::Path;

/// The route that deletes one.
pub(super) struct Deleting;

impl Deleting {
    pub(super) fn route(
        req: &HttpRequest,
        path: &web::Path<(String, String)>,
        state: &web::Data<State>,
    ) -> Answer {
        let caller = server::caller(req, state)?;
        need_scope(&caller, "repository", true)?;
        let (repo, permission) = find_repo(state, &caller, &path.0, &path.1)?;
        Managing::Delete.by(permission)?;
        state.importing().call_off(repo.id());
        state.store().delete_repo(repo.id())?;
        Self::folder(&state.config().repo_path(repo.owner(), repo.name()));
        let wiki = state.config().wiki_path(repo.owner(), repo.name());
        if wiki.exists() {
            Self::folder(&wiki);
        }
        tracing::info!(
            repo = format!("{}/{}", repo.owner(), repo.name()),
            "repository deleted"
        );
        Ok(HttpResponse::NoContent().finish())
    }

    fn folder(dir: &Path) {
        if let Err(error) = std::fs::remove_dir_all(dir) {
            tracing::warn!(dir = %dir.display(), error = ?error, "a deleted repository's folder stayed");
        }
        Stores::remove(dir);
    }
}
