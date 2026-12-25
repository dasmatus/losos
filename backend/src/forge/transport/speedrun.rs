//! speedrun's own protocol: a repository's store answers speedrun
//! clients through `speedrun serve refs|upload|receive`, piped the way
//! git's service calls are. A push is exported to the `.git` before
//! the answer ends, so git clients and the pages see it at once.

use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::wire::{Service, Verb};
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

use super::super::server::{self, State};
use super::super::store::Stores;
use super::{authorize, internal};

/// The three calls below a repository's address.
pub(super) struct SpeedrunCalls;

pub(super) type RepoPath = web::Path<(String, String)>;

impl SpeedrunCalls {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/{owner}/{repo}/speedrun/refs", web::get().to(Self::refs))
            .route(
                "/{owner}/{repo}/speedrun/upload",
                web::post().to(Self::upload),
            )
            .route(
                "/{owner}/{repo}/speedrun/receive",
                web::post().to(Self::receive),
            );
    }

    /// The answer of a box that runs without speedrun.
    pub(super) fn git_only() -> HttpResponse {
        HttpResponse::NotFound().json(server::message("This box serves git only."))
    }

    /// `speedrun serve <verb>` on the repository's store, which first
    /// takes in what git received meanwhile.
    pub(super) fn serve(state: &State, bin: &Path, verb: Verb, dir: &Path) -> Command {
        let mut cmd = Command::new(bin);
        cmd.args(["serve", verb.word(), "--store"])
            .arg(Stores::beside(dir))
            .arg("--git-dir")
            .arg(dir)
            .env("RUST_LOG", "error")
            .env("PATH", Stores(&state.config).tool_path());
        cmd
    }

    async fn refs(req: HttpRequest, path: RepoPath, state: web::Data<State>) -> HttpResponse {
        let (owner, repo) = path.into_inner();
        let Some(bin) = state.config.speedrun.clone() else {
            return Self::git_only();
        };
        let dir = match authorize(&req, &state, &owner, &repo, Service::UploadPack, false) {
            Ok(v) => v.dir,
            Err(fail) => return actix_web::ResponseError::error_response(&fail),
        };
        let out = Self::serve(&state, &bin, Verb::Refs, &dir)
            .stdin(Stdio::null())
            .output()
            .await;
        match out {
            Ok(o) if o.status.success() => HttpResponse::Ok()
                .content_type("text/plain; charset=utf-8")
                .insert_header(("Cache-Control", "no-cache, max-age=0, must-revalidate"))
                .body(o.stdout),
            Ok(o) => internal(String::from_utf8_lossy(&o.stderr).into_owned()),
            Err(e) => internal(e),
        }
    }

    async fn upload(
        req: HttpRequest,
        path: RepoPath,
        payload: web::Payload,
        state: web::Data<State>,
    ) -> HttpResponse {
        Self::rpc(req, path, payload, state, Service::UploadPack).await
    }

    async fn receive(
        req: HttpRequest,
        path: RepoPath,
        payload: web::Payload,
        state: web::Data<State>,
    ) -> HttpResponse {
        Self::rpc(req, path, payload, state, Service::ReceivePack).await
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::test_box::state_at;
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn speedrun_is_asked_a_verb_and_nothing_from_the_request() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_at(tmp.path());
        let dir = state.config.repo_path("matus", "notes");
        let cmd = SpeedrunCalls::serve(&state, Path::new("speedrun"), Verb::Receive, &dir);
        let args: Vec<&OsStr> = cmd.as_std().get_args().collect();
        let store = Stores::beside(&dir);
        let want: [&OsStr; 6] = [
            "serve".as_ref(),
            "receive".as_ref(),
            "--store".as_ref(),
            store.as_os_str(),
            "--git-dir".as_ref(),
            dir.as_os_str(),
        ];
        assert_eq!(args, want);
    }
}
