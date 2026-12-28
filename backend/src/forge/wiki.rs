//! A repository's wiki: pages of Markdown in a Git repository of their own,
//! `<name>.wiki.git` beside the code, as GitHub keeps them.
//!
//! Whoever may read the repository reads its wiki, and whoever may push to
//! it writes the wiki, in the browser (these routes) or with git
//! (`git clone https://<box>/git/<owner>/<name>.wiki.git`, [`super::transport`]).
//! A page is one file, `Getting-started.md` for "Getting started";
//! `_Sidebar.md` and `_Footer.md` frame every page, as on GitHub.
//!
//! A wiki is a space of LosOS Wiki: edited in the admin UI's `/wikis`, read
//! as a site of its own at `/wiki/<owner>/<name>/`. The field `wikis` lists
//! every wiki the caller may read, for the directory there; with `q`, the
//! pages whose title or text holds it. The rules are
//! [`losos_forge_core::wiki`]; here are the routes and the calls to git.

use super::api::{find_repo, need_person, need_scope, seen_by_nobody, visible, Answer};
use super::db::{Permission, Repo};
use super::gitcmd::FileChange;
use super::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::wiki::{
    Frame, Overview, Page, PageName, PageText, PageView, Pages, Picture, Planned, Save, Search,
    Site,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

pub fn routes(scope: actix_web::Scope) -> actix_web::Scope {
    scope
        .route("/wikis", web::get().to(directory))
        .route("/repos/{owner}/{repo}/wiki", web::get().to(overview))
        .route("/repos/{owner}/{repo}/wiki/search", web::get().to(search))
        .route(
            "/repos/{owner}/{repo}/wiki/pages/{page:.*}",
            web::get().to(page),
        )
        .route(
            "/repos/{owner}/{repo}/wiki/pages/{page:.*}",
            web::put().to(save),
        )
        .route(
            "/repos/{owner}/{repo}/wiki/pages/{page:.*}",
            web::delete().to(remove),
        )
}

// ── The wiki on disk ────────────────────────────────────────────────────────

struct Wiki {
    dir: PathBuf,
    branch: String,
    /// `None` until the first page.
    commit: Option<String>,
}

fn open(state: &State, repo: &Repo) -> Result<Wiki, Fail> {
    let dir = state.config().wiki_path(repo.owner(), repo.name());
    if !dir.join("HEAD").exists() {
        return Ok(Wiki {
            dir,
            branch: Site::first_branch().to_string(),
            commit: None,
        });
    }
    let head = state
        .git()
        .run(&dir, &["symbolic-ref", "--short", "HEAD"])
        .map_or_else(
            |_| Site::first_branch().to_string(),
            |s| s.trim().to_string(),
        );
    let mut branch = head.clone();
    let mut commit = state.git().commit_of(&dir, &head)?;
    // A wiki whose HEAD names a branch it lacks (an old wiki on `master`
    // with HEAD at `main`): its one branch.
    if commit.is_none() {
        if let Some(r) = state
            .git()
            .refs(&dir)?
            .into_iter()
            .find(|r| r.name().starts_with("refs/heads/"))
        {
            branch = r.name().trim_start_matches("refs/heads/").to_string();
            commit = Some(r.sha().clone());
        }
    }
    Ok(Wiki {
        dir,
        branch,
        commit,
    })
}

/// Every page of a wiki, by name.
fn pages(state: &State, wiki: &Wiki) -> Result<Pages, Fail> {
    let Some(commit) = &wiki.commit else {
        return Ok(Pages::default());
    };
    Ok(Pages::among(state.git().files(&wiki.dir, commit)?))
}

fn readable(
    req: &HttpRequest,
    state: &State,
    owner: &str,
    name: &str,
) -> Result<(Repo, Permission), Fail> {
    let c = server::caller(req, state)?;
    seen_by_nobody(state, &c)?;
    need_scope(&c, "repository", false)?;
    find_repo(state, &c, owner, name)
}

// ── Reading ─────────────────────────────────────────────────────────────────

async fn overview(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let (repo, p) = readable(&req, &state, &path.0, &path.1)?;
    let wiki = open(&state, &repo)?;
    let entries = pages(&state, &wiki)?;
    let last = match &wiki.commit {
        Some(c) => state.git().log(&wiki.dir, None, c, 1)?.into_iter().next(),
        None => None,
    };
    let clone_url = Site::clone_url(&super::api::clone_url(&req, &state, &repo));
    let overview = Overview::new(&entries, p, &clone_url, &wiki.branch)
        .with_exists(wiki.commit.is_some())
        .with_last(last.as_ref());
    Ok(HttpResponse::Ok().json(overview.json()))
}

/// The text of `page`, cut at [`PageText::most_bytes`].
fn text_of(state: &State, wiki: &Wiki, page: &Page) -> Result<String, Fail> {
    let (bytes, size) = state
        .git()
        .blob(&wiki.dir, page.oid(), PageText::most_bytes())?;
    Ok(PageText::shown(&bytes, size))
}

/// The frame nearest to the page `name`: its name and its text.
fn frame<'a>(
    state: &State,
    wiki: &Wiki,
    list: &'a Pages,
    name: &str,
    frame: Frame,
) -> Result<Option<(&'a str, String)>, Fail> {
    list.frame(name, frame)
        .map(|page| text_of(state, wiki, page).map(|text| (page.name(), text)))
        .transpose()
}

async fn page(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    state: web::Data<State>,
) -> Answer {
    let (repo, _) = readable(&req, &state, &path.0, &path.1)?;
    let name = PageName::clean(&path.2)?;
    page_json(&state, &repo, &name)
}

fn page_json(state: &State, repo: &Repo, name: &str) -> Answer {
    let wiki = open(state, repo)?;
    let list = pages(state, &wiki)?;
    let found = list.asked(name)?;
    let commit = wiki.commit.clone().unwrap_or_default();
    let history =
        state
            .git()
            .changes(&wiki.dir, &commit, found.path(), PageView::most_changes())?;
    let sidebar = frame(state, &wiki, &list, found.name(), Frame::Sidebar)?;
    let footer = frame(state, &wiki, &list, found.name(), Frame::Footer)?;
    let view = PageView::new(found, &commit, text_of(state, &wiki, found)?)
        .with_history(&history)
        .with_sidebar(sidebar)
        .with_footer(footer);
    Ok(HttpResponse::Ok().json(view.json()))
}

pub(super) async fn raw(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    state: web::Data<State>,
) -> Answer {
    let (repo, _) = readable(&req, &state, &path.0, &path.1)?;
    let file = path.2.trim_matches('/');
    let mime = Picture::content_type(file).ok_or_else(|| Fail::not_found("picture"))?;
    let wiki = open(&state, &repo)?;
    let Some(commit) = &wiki.commit else {
        return Err(Fail::not_found("picture"));
    };
    let (_, oid, _) = state
        .git()
        .files(&wiki.dir, commit)?
        .into_iter()
        .find(|(p, _, _)| p == file)
        .ok_or_else(|| Fail::not_found("picture"))?;
    let (bytes, size) = state.git().blob(&wiki.dir, &oid, Picture::most_bytes())?;
    if size > bytes.len() {
        return Err(Fail::not_found("picture"));
    }
    Ok(HttpResponse::Ok()
        .content_type(mime)
        .insert_header(("X-Content-Type-Options", "nosniff"))
        .insert_header(("Cache-Control", "private, no-cache"))
        .insert_header(("ETag", format!("\"{oid}\"")))
        .body(bytes))
}

// ── Writing ─────────────────────────────────────────────────────────────────

fn writable(
    req: &HttpRequest,
    state: &State,
    owner: &str,
    name: &str,
) -> Result<(Repo, super::db::User), Fail> {
    let c = server::caller(req, state)?;
    let user = need_person(&c)?.clone();
    need_scope(&c, "repository", true)?;
    let (repo, p) = find_repo(state, &c, owner, name)?;
    Site::check_writable(p)?;
    Ok((repo, user))
}

async fn save(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    body: web::Json<Save>,
    state: web::Data<State>,
) -> Answer {
    let (repo, user) = writable(&req, &state, &path.0, &path.1)?;
    let name = PageName::clean(&path.2)?;
    PageText::check(body.text())?;
    let mut wiki = open(&state, &repo)?;
    if !wiki.dir.join("HEAD").exists() {
        state.git().init_bare(&wiki.dir, Site::first_branch())?;
        wiki = open(&state, &repo)?;
    }
    let planned = body.plan(&pages(&state, &wiki)?, &name)?;
    let text = PageText::kept(body.text());
    let who = super::gitcmd::Signature::of(&user);
    state
        .git()
        .write_file(
            &wiki.dir,
            &wiki.branch,
            wiki.commit.as_deref(),
            &FileChange::build()
                .path(planned.file())
                .bytes(Some(text.as_bytes()))
                .message(planned.message())
                .done(),
            &who,
        )
        .map_err(|_| Save::changed_meanwhile())?;
    tracing::info!(
        wiki = format!("{}/{}", repo.owner(), repo.name()),
        page = planned.file(),
        "wiki page saved"
    );
    page_json(
        &state,
        &repo,
        PageName::of_file(planned.file()).unwrap_or(&name),
    )
}

#[derive(Deserialize)]
struct RemoveQuery {
    sha: Option<String>,
}

async fn remove(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    query: web::Query<RemoveQuery>,
    state: web::Data<State>,
) -> Answer {
    let (repo, user) = writable(&req, &state, &path.0, &path.1)?;
    let name = PageName::clean(&path.2)?;
    let wiki = open(&state, &repo)?;
    let planned = Planned::removal(&pages(&state, &wiki)?, &name, query.sha.as_deref())?;
    state
        .git()
        .write_file(
            &wiki.dir,
            &wiki.branch,
            wiki.commit.as_deref(),
            &FileChange::build()
                .path(planned.file())
                .bytes(None)
                .message(planned.message())
                .done(),
            &super::gitcmd::Signature::of(&user),
        )
        .map_err(|_| Save::changed_meanwhile())?;
    Ok(HttpResponse::NoContent().finish())
}

// ── The directory ───────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct DirectoryQuery {
    #[serde(default)]
    q: String,
}

async fn directory(
    req: HttpRequest,
    query: web::Query<DirectoryQuery>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "repository", false)?;
    let wanted = Search::of(&query.q);
    let mut wikis = Vec::new();
    let mut hits = Vec::new();
    let mut repos = visible(&state, &c, state.store().all_repos()?)?;
    repos.sort_by_cached_key(|(repo, _)| Site::of(repo).order());
    for (repo, p) in repos {
        let wiki = open(&state, &repo)?;
        let Some(commit) = wiki.commit.clone() else {
            continue;
        };
        let entries = pages(&state, &wiki)?;
        if entries.listed().next().is_none() {
            continue;
        }
        let last = state
            .git()
            .log(&wiki.dir, None, &commit, 1)?
            .into_iter()
            .next();
        wikis.push(Site::of(&repo).row(p, &entries, last.as_ref()));
        if hits.len() < Search::most_hits() {
            hits.extend(find(&state, &repo, &wiki, &entries, wanted)?);
        }
    }
    hits.truncate(Search::most_hits());
    Ok(HttpResponse::Ok().json(json!({ "wikis": wikis, "hits": hits })))
}

/// What one wiki answers a search with ([`Search::hits`]).
fn find(
    state: &State,
    repo: &Repo,
    wiki: &Wiki,
    list: &Pages,
    wanted: Option<Search<'_>>,
) -> Result<Vec<Value>, Fail> {
    let (Some(wanted), Some(commit)) = (wanted, &wiki.commit) else {
        return Ok(Vec::new());
    };
    let lines = state
        .git()
        .grep(&wiki.dir, commit, wanted.words(), "*.md", 3)?;
    Ok(wanted.hits(Site::of(repo), list, &lines))
}

/// `GET …/wiki/search?q=`: one wiki's hits, for its published site.
async fn search(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    query: web::Query<DirectoryQuery>,
    state: web::Data<State>,
) -> Answer {
    let (repo, _) = readable(&req, &state, &path.0, &path.1)?;
    let wiki = open(&state, &repo)?;
    let list = pages(&state, &wiki)?;
    let hits = find(&state, &repo, &wiki, &list, Search::of(&query.q))?;
    Ok(HttpResponse::Ok().json(json!({ "hits": hits })))
}
