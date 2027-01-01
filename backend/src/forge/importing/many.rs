//! Every repository of a person or a group at once: first what there is,
//! then those that were chosen.

use super::finding::Found;
use super::{Importing, Made};
use crate::forge::api::{self, Answer};
use crate::forge::db::{Permission, User};
use crate::forge::fail::Fail;
use crate::forge::server::State;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::import::{NewImport, NewImports, Site};
use serde_json::{json, Value};

impl Importing {
    /// What the address names, with nothing brought over yet.
    pub(super) async fn find(
        req: HttpRequest,
        body: web::Json<NewImport>,
        state: web::Data<State>,
    ) -> Answer {
        let user = Self::person(&req, &state)?;
        let found = web::block(move || Self::list(&state, &user, &body))
            .await
            .map_err(|error| Fail::from(anyhow::anyhow!("{error}")))??;
        Ok(HttpResponse::Ok().json(found))
    }

    fn list(state: &State, user: &User, asked: &NewImport) -> Result<Value, Fail> {
        let found = Found::at(&state.config().outside, &asked.address()?, asked.token())?;
        let source = found.forge().source();
        let names = NewImports::names(source, found.repos());
        let mut repos = Vec::new();
        for (about, name) in found.repos().iter().zip(names) {
            let here = state.store().repo(user.login(), &name)?.is_some();
            repos.push(json!({
                "name": name,
                "source": about.source().text(),
                "description": about.description(),
                "private": about.private(),
                "fork": about.fork(),
                "taken": here,
            }));
        }
        Ok(json!({
            "site": Site::called(source.host()),
            "source": source.text(),
            "profile": found.is_profile(),
            "repos": repos,
        }))
    }

    /// The chosen ones, all there at once and filled one after another.
    pub(super) async fn create_many(
        req: HttpRequest,
        body: web::Json<NewImports>,
        state: web::Data<State>,
    ) -> Answer {
        let user = Self::person(&req, &state)?;
        let begin = state.clone();
        let (made, left) = web::block(move || Self::begin_many(&begin, &user, &body))
            .await
            .map_err(|error| Fail::from(anyhow::anyhow!("{error}")))??;
        let json = |repo| api::repo_json(&req, &state, repo, Permission::Admin);
        let repos: Vec<Value> = made.iter().map(json).collect();
        Ok(HttpResponse::Created().json(json!({ "repos": repos, "left": left })))
    }

    fn begin_many(
        state: &web::Data<State>,
        user: &User,
        asked: &NewImports,
    ) -> Result<(Vec<crate::forge::db::Repo>, Vec<Value>), Fail> {
        let from = asked.from();
        let open_to = from.visibility(state.config().default_private)?;
        let found = Found::at(&state.config().outside, &from.address()?, from.token())?;
        let names = NewImports::names(found.forge().source(), found.repos());
        let (mut made, mut left): (Vec<Made>, Vec<Value>) = (Vec::new(), Vec::new());
        for (about, name) in found.repos().iter().zip(&names) {
            if !asked.wants(name) {
                continue;
            }
            let open_to = NewImports::open_to(open_to, about);
            match Self::make(state, user, name, open_to, about, found.forge()) {
                Ok(one) => made.push(one),
                Err(why) => left.push(json!({ "name": name, "why": why.message() })),
            }
        }
        let repos = made.iter().map(|one| one.repo.clone()).collect();
        Self::fill(state, made);
        Ok((repos, left))
    }
}
