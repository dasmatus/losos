//! Bringing a repository over from GitHub: its code, issues, pull
//! requests, labels, comments and checks, under the numbers, names and
//! dates they had. A person gives the address and, for a private or a large
//! repository, a token; the repository is there at once and fills up while
//! its pages say how far it is ([`losos_forge_core::github::Progress`]).

use super::api::{self, Answer};
use super::db::{Exists, Permission, Repo, User};
use super::fail::Fail;
use super::server::{self, State};
use actix_web::{web, HttpRequest, HttpResponse};
use github::Github;
use losos_forge_core::github::{About, NewImport, Page, Source, Trouble};
use losos_forge_core::Names;
use std::sync::{Mutex, PoisonError};
use under_way::UnderWay;
use work::Work;

mod again;
mod github;
mod under_way;
mod work;

/// Imports run one after another: each may take the box's memory and line.
#[derive(Default)]
pub(crate) struct Importing {
    turn: Mutex<()>,
    under_way: UnderWay,
}

impl Importing {
    pub(super) fn routes(scope: actix_web::Scope) -> actix_web::Scope {
        scope.route("/user/repos/import", web::post().to(Self::create))
    }

    async fn create(
        req: HttpRequest,
        body: web::Json<NewImport>,
        state: web::Data<State>,
    ) -> Answer {
        let caller = server::caller(&req, &state)?;
        let user = api::need_person(&caller)?.clone();
        api::need_scope(&caller, "repository", true)?;
        let body = body.into_inner();
        let source = body.source()?;
        let token = body.token()?;
        let begin = state.clone();
        let repo = web::block(move || Self::begin(&begin, &user, &body, &source, token))
            .await
            .map_err(|error| Fail::from(anyhow::anyhow!("{error}")))??;
        let made = api::repo_json(&req, &state, &repo, Permission::Admin);
        Ok(HttpResponse::Created().json(made))
    }

    /// The repository is going, so whatever is still on its way there stops:
    /// the next repository made may get the same id and the same folder.
    pub(super) fn call_off(&self, repo_id: i64) {
        self.under_way.call_off(repo_id);
    }

    /// Ask GitHub what the repository is, make one like it, and leave the
    /// rest to a thread.
    fn begin(
        state: &web::Data<State>,
        user: &User,
        asked: &NewImport,
        source: &Source,
        token: Option<String>,
    ) -> Result<Repo, Fail> {
        let github = Github::new(state.config().outside.clone(), source.clone(), token);
        let about: About = github.one(Page::About).map_err(NewImport::refused)?;
        let name = asked.name().unwrap_or(about.name());
        let branch = Names::branch(about.default_branch()).unwrap_or("main");
        let repo = api::create_repo(
            state,
            user,
            name,
            about.description(),
            asked.visibility(state.config().default_private)?,
            branch,
            false,
        )
        .map_err(|error| match error.downcast_ref::<Exists>() {
            Some(_) => Fail::from(error),
            None => Fail::bad(error.to_string()),
        })?;
        state.store().start_import(repo.id(), source)?;
        let going = state.importing().under_way.begin(repo.id());
        let (state, made) = (state.clone(), repo.clone());
        std::thread::spawn(move || {
            let turn = state.importing().turn.lock();
            let _turn = turn.unwrap_or_else(PoisonError::into_inner);
            Work::new(&state, &made, &github, &going).run();
            state.importing().under_way.end(made.id(), &going);
        });
        Ok(repo)
    }
}

/// Why a step did not finish: something the person can be told, nobody
/// waiting for it any more, or the box's own fault, for the log.
pub(crate) enum Stop {
    Said(Trouble),
    /// The repository was deleted meanwhile.
    CalledOff,
    Broke(anyhow::Error),
}

impl<E: Into<anyhow::Error>> From<E> for Stop {
    fn from(error: E) -> Stop {
        Stop::Broke(error.into())
    }
}

#[cfg(test)]
mod tests;
