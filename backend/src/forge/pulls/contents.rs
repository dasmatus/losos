//! What a pull request holds, and what one not yet opened would hold.

use super::{Asked, Pulls};
use crate::forge::api::Answer;
use crate::forge::db::Repo;
use crate::forge::fail::Fail;
use crate::forge::server::State;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::pulls::{Branches, Comparison, Standing, Views};

pub(super) struct Contents;

impl Contents {
    pub(super) fn commits(
        req: &HttpRequest,
        path: &(String, String, i64),
        state: &State,
    ) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), false)?;
        let commits = asked.pulls().commits(asked.pull())?;
        Ok(HttpResponse::Ok().json(Views::commits(&commits)))
    }

    pub(super) async fn files(
        req: HttpRequest,
        path: web::Path<(String, String, i64)>,
        state: web::Data<State>,
    ) -> Answer {
        let (_, repo, pull, _, _) =
            Asked::find(&req, &state, (&path.0, &path.1, path.2), false)?.into_parts();
        let files = web::block({
            let state = state.clone();
            move || {
                let pulls = Pulls::new(&state, &repo);
                pulls.diff(&pull)
            }
        })
        .await
        .map_err(|error| Fail::from(anyhow::anyhow!("{error}")))??;
        Ok(HttpResponse::Ok().json(Views::files(&files)))
    }

    /// `base...head`: what a pull request from `head` into `base` would hold,
    /// for the page that opens one.
    pub(super) async fn compare(
        req: HttpRequest,
        path: web::Path<(String, String, String)>,
        state: web::Data<State>,
    ) -> Answer {
        let named = (path.0.as_str(), path.1.as_str());
        let (_, repo, _) = Asked::repository(&req, &state, "repository", false, named)?;
        let branches = Branches::compared(&path.2)?;
        let at = |branch: &str| -> Result<(String, String), Fail> {
            let pulls = Pulls::new(&state, &repo);
            let commit = pulls.commit(branch)?;
            let commit = commit.ok_or_else(|| Fail::not_found("branch"))?;
            Ok((branch.to_string(), commit))
        };
        let (base, head) = (at(branches.base())?, at(branches.head())?);
        let compared = web::block(move || Self::comparison(&state, &repo, base, head))
            .await
            .map_err(|error| Fail::from(anyhow::anyhow!("{error}")))??;
        Ok(HttpResponse::Ok().json(compared.json()))
    }

    fn comparison(
        state: &State,
        repo: &Repo,
        base: (String, String),
        head: (String, String),
    ) -> anyhow::Result<Comparison> {
        let pulls = Pulls::new(state, repo);
        let (git, dir) = (state.git(), pulls.dir());
        let template = pulls.template(&base.1)?;
        let merge_base = git.merge_base(&dir, &base.1, &head.1)?;
        let (ahead, behind) = git.ahead_behind(&dir, &base.1, &head.1)?;
        let commits = pulls.commits_between(Some(&base.1), &head.1)?;
        let left = merge_base.as_deref().unwrap_or(&base.1);
        let files = git.diff(&dir, left, &head.1)?;
        let tried = match merge_base {
            Some(_) => Some(git.merge_tree(&dir, &base.1, &head.1)?),
            None => None,
        };
        Ok(Comparison::build()
            .base(base)
            .head(head)
            .merge_base(merge_base)
            .ahead(ahead)
            .behind(behind)
            .mergeable(Standing::merges(tried.as_ref()))
            .commits(commits)
            .files(files)
            .template(template)
            .done())
    }
}
