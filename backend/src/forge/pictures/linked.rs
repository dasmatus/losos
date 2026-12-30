//! Pictures of other sites on the box's own pages. The person's browser
//! asks the box, and the box asks the site, so the site never learns who
//! is reading. The box reads only an address that somebody wrote on that
//! very page. A picture that is a commit's file on GitHub comes from the
//! repository itself when it has the commit.

use super::Pictures;
use crate::forge::api::{find_issue, Answer};
use crate::forge::db::{Issue, Permission, Repo};
use crate::forge::server::{Fail, State};
use crate::forge::tracker::api::{caller, find_ticket};
use crate::forge::tracker::store::Ticket;
use actix_web::{web, HttpRequest};
use kept::Kept;
use losos_forge_core::outside::{Ask, Linked};
use losos_forge_core::wiki::Picture;
use serde::Deserialize;
use tokio::sync::Semaphore;

mod kept;

/// Which picture is wanted.
#[derive(Deserialize)]
pub(in crate::forge) struct Wanted {
    url: String,
}

/// The two routes, and what they share: the turns at the fetcher and the
/// pictures read last.
pub(in crate::forge) struct LinkedPictures {
    turns: Semaphore,
    kept: Kept,
}

impl Default for LinkedPictures {
    /// The fetcher takes this many questions at once
    /// (`MaxConnections=` in `modules/repos-outside.nix`).
    fn default() -> LinkedPictures {
        LinkedPictures {
            turns: Semaphore::new(6),
            kept: Kept::default(),
        }
    }
}

impl LinkedPictures {
    /// One of the pictures in a pull request or an issue of a repository:
    /// its description, comments, reviews or line comments.
    pub(in crate::forge) async fn of_issue(
        req: HttpRequest,
        path: web::Path<(String, String, i64)>,
        wanted: web::Query<Wanted>,
        state: web::Data<State>,
    ) -> Answer {
        let (owner, name, number) = path.into_inner();
        let (repo, issue) = find_issue(&req, &state, &owner, &name, number)?;
        let linked = Self::written_in(&wanted, &Self::words(&state, &issue)?)?;
        if let Some(found) = Self::from_the_repository(&state, &repo, linked)? {
            return Pictures::answer(Some(found));
        }
        Self::from_the_site(&state, linked).await
    }

    /// One of the pictures in an issue of the tracker.
    pub(in crate::forge) async fn of_ticket(
        req: HttpRequest,
        key: web::Path<String>,
        wanted: web::Query<Wanted>,
        state: web::Data<State>,
    ) -> Answer {
        let asker = caller(&req, &state, false)?;
        let (ticket, _, _) = find_ticket(&state, &asker, &key, Permission::Read)?;
        let linked = Self::written_in(&wanted, &Self::ticket_words(&state, &ticket)?)?;
        Self::from_the_site(&state, linked).await
    }

    /// Everything somebody wrote on the page of `issue`.
    fn words(state: &State, issue: &Issue) -> anyhow::Result<Vec<String>> {
        let store = state.store();
        let mut words = vec![issue.body().clone()];
        words.extend(store.comments(issue.id())?.iter().map(|c| c.body().clone()));
        words.extend(store.reviews(issue.id())?.iter().map(|r| r.body().clone()));
        let lines = store.review_comments(issue.id())?;
        words.extend(lines.iter().map(|line| line.body().clone()));
        Ok(words)
    }

    fn ticket_words(state: &State, ticket: &Ticket) -> anyhow::Result<Vec<String>> {
        let mut words = vec![ticket.body().clone()];
        let comments = state.store().ticket_comments(ticket.id())?;
        words.extend(comments.iter().map(|c| c.body().clone()));
        Ok(words)
    }

    fn written_in<'a>(wanted: &'a Wanted, words: &[String]) -> Result<Linked<'a>, Fail> {
        Linked::parse(&wanted.url)
            .filter(|linked| words.iter().any(|text| linked.is_in(text)))
            .ok_or_else(|| Fail::not_found("picture"))
    }

    fn from_the_repository(
        state: &State,
        repo: &Repo,
        linked: Linked<'_>,
    ) -> anyhow::Result<Option<Pictures>> {
        let Some(file) = linked.on_github() else {
            return Ok(None);
        };
        let dir = state.config().repo_path(repo.owner(), repo.name());
        match state.git().commit_starting(&dir, file.commit())? {
            Some(commit) => Pictures::read(state, &dir, &commit, file.path()),
            None => Ok(None),
        }
    }

    /// The picture as the site sends it, kept for a while so that a page
    /// read by many asks once.
    async fn from_the_site(state: &web::Data<State>, linked: Linked<'_>) -> Answer {
        let url = linked.url().to_owned();
        let shared = state.linked_pictures();
        if let Some(found) = shared.kept.get(&url) {
            return Pictures::answer(Some(found));
        }
        let Ok(_turn) = shared.turns.acquire().await else {
            return Err(Fail::not_found("picture"));
        };
        let (asker, ask) = (state.clone(), Ask::Picture { url: url.clone() });
        let said = web::block(move || asker.config().outside.ask(&ask)).await;
        let said = said.map_err(|error| Fail::from(anyhow::anyhow!("{error}")))?;
        if !said.error().is_empty() {
            tracing::info!(why = %said.error(), "a picture of another site was not read");
        }
        let mime = Picture::told_by_bytes(said.body()).filter(|_| said.status() == 200);
        let found = mime.map(|mime| Pictures::of_bytes(mime, said.body()));
        if let Some(picture) = &found {
            shared.kept.keep(url, picture);
        }
        Pictures::answer(found)
    }
}
