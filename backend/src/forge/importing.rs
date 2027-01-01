//! Bringing repositories over from other forges: the code of any that git
//! can clone, and what else a forge with an API has, with its names and dates.
//! The repositories are there at once and fill up while their pages say how
//! far they are ([`losos_forge_core::import::Progress`]).

use super::api::{self, Answer};
use super::db::{Exists, Permission, Repo, User};
use super::fail::Fail;
use super::server::{self, State};
use actix_web::{web, HttpRequest, HttpResponse};
use finding::Found;
use forge::Forge;
use losos_forge_core::import::{About, NewImport, Trouble};
use losos_forge_core::records::Visibility;
use losos_forge_core::Names;
use std::sync::{Mutex, PoisonError};
use under_way::{Going, UnderWay};
use work::Work;

mod again;
mod finding;
mod forge;
mod many;
mod under_way;
mod work;

/// Imports run one after another: each may take the box's memory and line.
#[derive(Default)]
pub(crate) struct Importing {
    turn: Mutex<()>,
    under_way: UnderWay,
}

/// A repository that was made for an import and is still empty.
struct Made {
    repo: Repo,
    forge: Forge,
    going: Going,
}

impl Importing {
    pub(super) fn routes(scope: actix_web::Scope) -> actix_web::Scope {
        scope
            .route("/user/repos/import", web::post().to(Self::create))
            .route("/user/repos/import/find", web::post().to(Self::find))
            .route("/user/repos/import/many", web::post().to(Self::create_many))
    }

    /// Who may import: a person, with a token that may write repositories.
    fn person(req: &HttpRequest, state: &State) -> Result<User, Fail> {
        let caller = server::caller(req, state)?;
        let user = api::need_person(&caller)?.clone();
        api::need_scope(&caller, "repository", true)?;
        Ok(user)
    }

    async fn create(
        req: HttpRequest,
        body: web::Json<NewImport>,
        state: web::Data<State>,
    ) -> Answer {
        let user = Self::person(&req, &state)?;
        let begin = state.clone();
        let repo = web::block(move || Self::begin(&begin, &user, &body))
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

    /// Ask the site what the repository is, make one like it, and leave the
    /// rest to a thread.
    fn begin(state: &web::Data<State>, user: &User, asked: &NewImport) -> Result<Repo, Fail> {
        let found = Found::at(&state.config().outside, &asked.address()?, asked.token())?;
        let [about] = found.repos() else {
            return Err(Fail::bad("That is the address of several repositories."));
        };
        if found.is_profile() {
            return Err(Fail::bad("That is the address of several repositories."));
        }
        let name = asked.name().unwrap_or(about.source().name());
        let open_to = asked.visibility(state.config().default_private)?;
        let made = Self::make(state, user, name, open_to, about, found.forge())?;
        let repo = made.repo.clone();
        Self::fill(state, vec![made]);
        Ok(repo)
    }

    /// An empty repository for `about`.
    fn make(
        state: &State,
        user: &User,
        name: &str,
        open_to: Visibility,
        about: &About,
        forge: &Forge,
    ) -> Result<Made, Fail> {
        let branch = about.default_branch().as_deref().unwrap_or("main");
        let branch = Names::branch(branch).unwrap_or("main");
        let description = about.description();
        let repo = api::create_repo(state, user, name, description, open_to, branch, false)
            .map_err(|error| match error.downcast_ref::<Exists>() {
                Some(_) => Fail::from(error),
                None => Fail::bad(error.to_string()),
            })?;
        state.store().start_import(repo.id(), about.source())?;
        let going = state.importing().under_way.begin(repo.id());
        Ok(Made {
            repo,
            forge: forge.beside(about.source()),
            going,
        })
    }

    /// Fill them, one after another, on a thread of their own.
    fn fill(state: &web::Data<State>, all: Vec<Made>) {
        let state = state.clone();
        std::thread::spawn(move || {
            for made in all {
                let turn = state.importing().turn.lock();
                let _turn = turn.unwrap_or_else(PoisonError::into_inner);
                Work::new(&state, &made.repo, &made.forge, &made.going).run();
                state.importing().under_way.end(made.repo.id(), &made.going);
            }
        });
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
