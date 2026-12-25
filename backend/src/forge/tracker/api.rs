//! The tracker's routes, behind LosOS Repos's GraphQL API (`forge::graph`), for
//! the Issues pages. Only people signed in (and the administrator) use it; a visitor
//! gets 401. An issue is named by its key everywhere (`LOS-12`), a project
//! by its key (`LOS`).

use super::store::{Actor, Change, NewTicket, Project, Ticket};
use crate::forge::api::{need_scope, Answer};
use crate::forge::auth::{Caller, Who};
use crate::forge::db::{Permission, User};
use crate::forge::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::tracker::pages::{IssuePage, Issues, ProjectPage, Projects};
use losos_forge_core::tracker::requests::{
    AiAsk, BulkChange, CommentText, CycleFields, IssueFields, LabelFields, MemberRole, NewRelation,
    NumberIn, ProjectFields, StateFields, ViewFields,
};
use losos_forge_core::tracker::{
    Calendar, Context, Filter, FilterQuery, Keys, Patch, Refused, Rights,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;

mod change_of;
use change_of::ChangeOf;

pub fn routes(scope: actix_web::Scope) -> actix_web::Scope {
    scope
        .route("/tracker", web::get().to(home))
        .route("/tracker/issues", web::get().to(list))
        .route("/tracker/issues", web::post().to(create))
        .route("/tracker/issues/bulk", web::post().to(bulk))
        .route("/tracker/issues/{key}", web::get().to(get))
        .route("/tracker/issues/{key}", web::patch().to(edit))
        .route("/tracker/issues/{key}", web::delete().to(delete))
        .route("/tracker/issues/{key}/comments", web::post().to(comment))
        .route("/tracker/issues/{key}/relations", web::post().to(relate))
        .route(
            "/tracker/issues/{key}/subscription",
            web::put().to(subscribe),
        )
        .route(
            "/tracker/issues/{key}/subscription",
            web::delete().to(unsubscribe),
        )
        .route("/tracker/issues/{key}/ai", web::post().to(ai))
        .route("/tracker/comments/{id}", web::patch().to(edit_comment))
        .route("/tracker/comments/{id}", web::delete().to(delete_comment))
        .route("/tracker/relations/{id}", web::delete().to(unrelate))
        .route("/tracker/projects", web::post().to(create_project))
        .route("/tracker/projects/{key}", web::get().to(project))
        .route("/tracker/projects/{key}", web::patch().to(edit_project))
        .route(
            "/tracker/projects/{key}/members/{login}",
            web::put().to(put_member),
        )
        .route(
            "/tracker/projects/{key}/members/{login}",
            web::delete().to(delete_member),
        )
        .route("/tracker/repos/{owner}/{repo}", web::get().to(repo_project))
        .route(
            "/tracker/projects/{key}/repos/{owner}/{repo}",
            web::put().to(link_repo),
        )
        .route(
            "/tracker/projects/{key}/repos/{owner}/{repo}",
            web::delete().to(unlink_repo),
        )
        .route("/tracker/projects/{key}/states", web::post().to(add_state))
        .route("/tracker/projects/{key}/labels", web::post().to(add_label))
        .route("/tracker/projects/{key}/cycles", web::post().to(add_cycle))
        .route("/tracker/states/{id}", web::patch().to(edit_state))
        .route("/tracker/states/{id}", web::delete().to(delete_state))
        .route("/tracker/labels/{id}", web::patch().to(edit_label))
        .route("/tracker/labels/{id}", web::delete().to(delete_label))
        .route("/tracker/cycles/{id}", web::patch().to(edit_cycle))
        .route("/tracker/cycles/{id}", web::delete().to(delete_cycle))
        .route("/tracker/views", web::get().to(views))
        .route("/tracker/views", web::post().to(save_view))
        .route("/tracker/views/{id}", web::patch().to(update_view))
        .route("/tracker/views/{id}", web::delete().to(delete_view))
        .route("/tracker/inbox", web::get().to(inbox))
        .route("/tracker/inbox/read", web::post().to(read_inbox))
}

// ── Who is asking ───────────────────────────────────────────────────────────

/// Someone signed in, or the administrator.
fn caller(req: &HttpRequest, state: &State, write: bool) -> Result<Caller, Fail> {
    let c = server::caller(req, state)?;
    if matches!(c.who, Who::Nobody) {
        return Err(Fail::unauthorized("Sign in to use the issues."));
    }
    need_scope(&c, "issue", write)?;
    Ok(c)
}

fn actor(c: &Caller) -> Actor {
    match c.user() {
        Some(u) => Actor::of(u),
        None => Actor::named("LosOS"),
    }
}

fn me(c: &Caller) -> Option<&User> {
    c.user()
}

/// The projects `c` may read, with what it may do in each.
fn readable(state: &State, c: &Caller) -> Result<Vec<(Project, Permission)>, Fail> {
    let mut out = Vec::new();
    for p in state.store.projects()? {
        let perm = state.store.project_permission(c, &p)?;
        if perm >= Permission::Read {
            out.push((p, perm));
        }
    }
    Ok(out)
}

fn find_project(
    state: &State,
    c: &Caller,
    key: &str,
    need: Permission,
) -> Result<(Project, Permission), Fail> {
    let p = state
        .store
        .project(key)?
        .ok_or_else(|| Fail::not_found("project"))?;
    let perm = state.store.project_permission(c, &p)?;
    Rights::project(perm, need)?;
    Ok((p, perm))
}

fn find_ticket(
    state: &State,
    c: &Caller,
    key: &str,
    need: Permission,
) -> Result<(Ticket, Project, Permission), Fail> {
    let (key_part, number) = Keys::parse(key).ok_or_else(|| Fail::not_found("issue"))?;
    let t = state
        .store
        .ticket(&key_part, number)?
        .ok_or_else(|| Fail::not_found("issue"))?;
    let p = state
        .store
        .project_by_id(t.project_id)?
        .ok_or_else(|| Fail::not_found("issue"))?;
    let perm = state.store.project_permission(c, &p)?;
    Rights::issue(perm, need)?;
    Ok((t, p, perm))
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn base(state: &State) -> String {
    crate::forge::api::base(state)
}

// ── Shapes ──────────────────────────────────────────────────────────────────

fn project_json(state: &State, p: &Project, permission: Permission) -> Result<Value, Fail> {
    let mut repos = Vec::new();
    for id in state.store.project_repo_ids(p.id)? {
        repos.extend(state.store.repo_by_id(id)?);
    }
    let page = ProjectPage {
        repos,
        permission,
        states: state.store.workflow(p.id)?,
        labels: state.store.project_labels(p.id)?,
        cycles: state.store.cycles(p.id)?,
    };
    Ok(page.show(p))
}

// ── Home, lists ─────────────────────────────────────────────────────────────

async fn home(req: HttpRequest, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, false)?;
    let mut projects = Vec::new();
    let all = readable(&state, &c)?;
    let ids: Vec<i64> = all.iter().map(|(p, _)| p.id).collect();
    let tickets = state.store.tickets_of(&ids)?;
    for (p, perm) in &all {
        let mut v = project_json(&state, p, *perm)?;
        v["counts"] = Projects::counts(p.id, &tickets);
        projects.push(v);
    }
    let (views, unread, assigned) = match me(&c) {
        Some(u) => (
            state.store.views_for(u.id)?,
            state.store.unread(u.id)?,
            Projects::assigned(&u.login, &tickets),
        ),
        None => (Vec::new(), 0, 0),
    };
    Ok(HttpResponse::Ok().json(json!({
        "me": me(&c).map(|u| u.login.clone()),
        "projects": projects,
        "views": views,
        "unread": unread,
        "assigned": assigned,
        "people": Projects::people(&state.store.users()?),
        "ai": state.reviewer.available() && !crate::ai::blocked("ISSUES"),
        "today": today(),
    })))
}

async fn list(req: HttpRequest, query: web::Query<FilterQuery>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, false)?;
    let filter = query.into_inner().into_filter().map_err(Fail::bad)?;
    Ok(HttpResponse::Ok().json(json!({ "issues": filtered(&state, &c, &filter)? })))
}

fn filtered(state: &State, c: &Caller, filter: &Filter) -> Result<Vec<Value>, Fail> {
    let all = readable(state, c)?;
    let keys: BTreeMap<i64, String> = all.iter().map(|(p, _)| (p.id, p.key.clone())).collect();
    let ids: Vec<i64> = all
        .iter()
        .filter(|(p, _)| filter.covers(&p.key))
        .map(|(p, _)| p.id)
        .collect();
    let mut cycles = Vec::new();
    for id in &ids {
        cycles.extend(state.store.cycles(*id)?);
    }
    let today = today();
    let cx = Context {
        me: me(c).map(|u| u.login.as_str()),
        today: &today,
        cycles: &cycles,
    };
    let list = filter.pick(state.store.tickets_of(&ids)?, &keys, &cx);
    let base = base(state);
    Ok(Issues { base: &base }.list(&list))
}

// ── One issue ───────────────────────────────────────────────────────────────

async fn get(req: HttpRequest, path: web::Path<String>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, false)?;
    let (t, p, perm) = find_ticket(&state, &c, &path, Permission::Read)?;
    full(&state, &c, &t, &p, perm)
}

fn full(state: &State, c: &Caller, t: &Ticket, p: &Project, permission: Permission) -> Answer {
    let base = base(state);
    let issues = Issues { base: &base };
    let project = project_json(state, p, permission)?;
    let comments = state.store.ticket_comments(t.id)?;
    let activity = state.store.ticket_activity(t.id)?;
    let mut relations = Vec::new();
    for relation in state.store.relations(t.id)? {
        // An issue of a project the reader cannot see is left out.
        if let Some(other) = state.store.ticket_by_id(relation.other_id)? {
            if let Some(op) = state.store.project_by_id(other.project_id)? {
                if state.store.project_permission(c, &op)? >= Permission::Read {
                    relations.push(issues.relation(&relation, &other));
                }
            }
        }
    }
    let page = IssuePage {
        project,
        comments,
        activity,
        relations,
        links: state.store.links(t.id)?,
        children: state.store.children(t.id)?,
        parent: match t.parent_id {
            Some(parent) => state.store.ticket_by_id(parent)?,
            None => None,
        },
        subscribers: state.store.subscribers(t.id)?,
        reader: me(c).map(|u| u.login.as_str()),
        permission,
    };
    Ok(HttpResponse::Ok().json(page.show(issues, t)))
}

fn change_of(
    state: &State,
    c: &Caller,
    project: &Project,
    f: &IssueFields,
    own: Option<i64>,
) -> Result<Change, Fail> {
    ChangeOf {
        state,
        caller: c,
        project,
    }
    .build(f, own)
}

async fn create(req: HttpRequest, body: web::Json<IssueFields>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, true)?;
    let key = body.project_key()?;
    let (p, perm) = find_project(&state, &c, key, Permission::Read)?;
    // Anyone who may read a repository may open an issue on it, as on any
    // forge; what the issue gets beyond its words is for its writers.
    let linked = !state.store.project_repo_ids(p.id)?.is_empty();
    if perm < Permission::Write && !(linked && c.allows("issue", true)) {
        find_project(&state, &c, key, Permission::Write)?;
    }
    body.check_titled()?;
    let words = body.words_only();
    let body = if perm < Permission::Write {
        &words
    } else {
        &*body
    };
    let change = change_of(&state, &c, &p, body, None)?;
    let repo_id = match body.number_in()? {
        NumberIn::Only => NumberIn::only(&state.store.project_repo_ids(p.id)?),
        NumberIn::Nowhere => None,
        NumberIn::Named(owner, name) => {
            let repo = state
                .store
                .repo(owner, name)?
                .ok_or_else(|| Fail::bad("No such repository."))?;
            NumberIn::check_linked(&state.store.project_repo_ids(p.id)?, repo.id)?;
            Some(repo.id)
        }
    };
    let new = NewTicket::from_change(change, repo_id);
    let who = actor(&c);
    let t = state.store.create_ticket(p.id, &new, &who)?;
    super::announce(&state.store, &t, "opened", &who.name);
    let perm = state.store.project_permission(&c, &p)?;
    let mut answer = full(&state, &c, &t, &p, perm)?;
    *answer.status_mut() = actix_web::http::StatusCode::CREATED;
    Ok(answer)
}

fn apply(state: &State, c: &Caller, t: &Ticket, p: &Project, f: &IssueFields) -> Result<(), Fail> {
    let change = change_of(state, c, p, f, Some(t.id))?;
    if !change.is_empty() {
        let who = actor(c);
        state
            .store
            .change_ticket(t.id, &change, &who)
            .map_err(bad_change)?;
        if let Some(now) = state.store.ticket_by_id(t.id)? {
            if let Some(action) = t.state.category.closing(now.state.category) {
                super::announce(&state.store, &now, action, &who.name);
            }
        }
    }
    if let Some(to) = f.project.as_deref() {
        if !to.eq_ignore_ascii_case(&p.key) {
            let (target, _) = find_project(state, c, to, Permission::Write)?;
            state.store.move_ticket(t.id, target.id, &actor(c))?;
        }
    }
    Ok(())
}

/// A change the store refused because of what it asked for.
fn bad_change(e: anyhow::Error) -> Fail {
    let text = e.to_string();
    if Refused::is_asked(&text) {
        Fail::bad(text)
    } else {
        e.into()
    }
}

async fn edit(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<IssueFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let (t, p, _) = find_ticket(&state, &c, &path, Permission::Write)?;
    apply(&state, &c, &t, &p, &body)?;
    let t = state
        .store
        .ticket_by_id(t.id)?
        .ok_or_else(|| Fail::not_found("issue"))?;
    let p = state
        .store
        .project_by_id(t.project_id)?
        .ok_or_else(|| Fail::not_found("project"))?;
    let perm = state.store.project_permission(&c, &p)?;
    full(&state, &c, &t, &p, perm)
}

async fn bulk(req: HttpRequest, body: web::Json<BulkChange>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, true)?;
    body.check()?;
    let mut changed = Vec::new();
    for key in &body.keys {
        let (t, p, _) = find_ticket(&state, &c, key, Permission::Write)?;
        // A state or label is named by category or name, which every
        // project has its own of.
        apply(&state, &c, &t, &p, &body.change)?;
        changed.push(key.clone());
    }
    Ok(HttpResponse::Ok().json(json!({ "changed": changed })))
}

async fn delete(req: HttpRequest, path: web::Path<String>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, true)?;
    let (t, _, _) = find_ticket(&state, &c, &path, Permission::Admin)?;
    state.store.delete_ticket(t.id)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn comment(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<CommentText>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let (t, _, _) = find_ticket(&state, &c, &path, Permission::Read)?;
    // Anyone who may read an issue may say something on it.
    body.check_new()?;
    let who = actor(&c);
    let comment = state.store.comment_ticket(t.id, &body.body, &who)?;
    super::announce(&state.store, &t, "commented", &who.name);
    Ok(HttpResponse::Created().json(comment))
}

fn own_comment(state: &State, c: &Caller, id: i64) -> Result<(), Fail> {
    let (ticket_id, author) = state
        .store
        .ticket_comment_owner(id)?
        .ok_or_else(|| Fail::not_found("comment"))?;
    let t = state
        .store
        .ticket_by_id(ticket_id)?
        .ok_or_else(|| Fail::not_found("comment"))?;
    let p = state
        .store
        .project_by_id(t.project_id)?
        .ok_or_else(|| Fail::not_found("comment"))?;
    let perm = state.store.project_permission(c, &p)?;
    Rights::comment(perm, author == me(c).map(|u| u.id))?;
    Ok(())
}

async fn edit_comment(
    req: HttpRequest,
    path: web::Path<i64>,
    body: web::Json<CommentText>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    own_comment(&state, &c, *path)?;
    body.check_edit()?;
    state.store.edit_ticket_comment(*path, &body.body)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn delete_comment(req: HttpRequest, path: web::Path<i64>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, true)?;
    own_comment(&state, &c, *path)?;
    state.store.delete_ticket_comment(*path)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn relate(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<NewRelation>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let (t, _, _) = find_ticket(&state, &c, &path, Permission::Write)?;
    let (other, _, _) =
        find_ticket(&state, &c, &body.other, Permission::Read).map_err(|_| body.no_other())?;
    body.check(t.id, other.id)?;
    state.store.relate(t.id, &body.kind, other.id, &actor(&c))?;
    Ok(HttpResponse::NoContent().finish())
}

async fn unrelate(req: HttpRequest, path: web::Path<i64>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, true)?;
    let (from, _) = state
        .store
        .relation_ends(*path)?
        .ok_or_else(|| Fail::not_found("relation"))?;
    let t = state
        .store
        .ticket_by_id(from)?
        .ok_or_else(|| Fail::not_found("relation"))?;
    let p = state
        .store
        .project_by_id(t.project_id)?
        .ok_or_else(|| Fail::not_found("relation"))?;
    let held = state.store.project_permission(&c, &p)?;
    Rights::sees(held, Permission::Write, "relation")?;
    state.store.unrelate(*path)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn subscribe(req: HttpRequest, path: web::Path<String>, state: web::Data<State>) -> Answer {
    follow(&req, &path, &state, true)
}

async fn unsubscribe(req: HttpRequest, path: web::Path<String>, state: web::Data<State>) -> Answer {
    follow(&req, &path, &state, false)
}

fn follow(
    req: &HttpRequest,
    path: &web::Path<String>,
    state: &web::Data<State>,
    on: bool,
) -> Answer {
    let c = caller(req, state, false)?;
    let u = me(&c)
        .ok_or_else(|| Fail::bad("The administrator follows nothing."))?
        .id;
    let (t, _, _) = find_ticket(state, &c, path, Permission::Read)?;
    state.store.set_subscribed(t.id, u, on)?;
    Ok(HttpResponse::NoContent().finish())
}

fn ics(body: String, name: &str) -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/calendar; charset=utf-8")
        .insert_header((
            "Content-Disposition",
            format!("attachment; filename=\"{name}.ics\""),
        ))
        .body(body)
}

fn host(req: &HttpRequest) -> String {
    req.connection_info().host().to_string()
}

pub(crate) async fn issue_calendar(
    req: HttpRequest,
    path: web::Path<String>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, false)?;
    let (t, _, _) = find_ticket(&state, &c, &path, Permission::Read)?;
    if t.due.is_none() {
        return Err(Fail::not_found("due date"));
    }
    let (host, base, now) = (host(&req), base(&state), chrono::Utc::now());
    let body = Calendar::new(&t.key, &host, &base, now).of(std::slice::from_ref(&t));
    Ok(ics(body, &t.key))
}

/// Everything given to the caller that has a due date: a calendar to
/// subscribe to with a token.
pub(crate) async fn my_calendar(req: HttpRequest, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, false)?;
    let login = me(&c).map_or_default(|u| u.login.clone());
    let filter = Filter::my_due();
    let all = readable(&state, &c)?;
    let ids: Vec<i64> = all.iter().map(|(p, _)| p.id).collect();
    let cx = Context {
        me: Some(&login),
        today: &today(),
        cycles: &[],
    };
    let list: Vec<Ticket> = state
        .store
        .tickets_of(&ids)?
        .into_iter()
        .filter(|t| filter.matches(t, "", &cx))
        .collect();
    let (host, base, now) = (host(&req), base(&state), chrono::Utc::now());
    let body = Calendar::new("LosOS Repos issues", &host, &base, now).of(&list);
    Ok(ics(body, "issues"))
}

/// The box's code model on one issue. It suggests; the person decides.
async fn ai(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<AiAsk>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, false)?;
    let (t, _, _) = find_ticket(&state, &c, &path, Permission::Read)?;
    if crate::ai::blocked("ISSUES") {
        return Err(Fail::new(
            actix_web::http::StatusCode::SERVICE_UNAVAILABLE,
            "Breaking down issues with AI is experimental and off. Turn it on under Settings → AI.",
        ));
    }
    let Some(config) = state.reviewer.config.clone() else {
        return Err(Fail::new(
            actix_web::http::StatusCode::SERVICE_UNAVAILABLE,
            "The box's AI is off. Turn the master AI switch off under Settings → AI, then turn on issue breakdown.",
        ));
    };
    let comments = state.store.ticket_comments(t.id)?;
    let prompt = body.prompt(&t, &comments)?;
    let reply = web::block(move || config.answer(prompt.system, &prompt.user, prompt.max_tokens))
        .await
        .map_err(|e| Fail::from(anyhow::anyhow!("{e}")))?
        .map_err(|e| {
            tracing::warn!(error = ?e, "the box's AI did not answer");
            Fail::new(
                actix_web::http::StatusCode::SERVICE_UNAVAILABLE,
                "The box's AI did not answer. It may still be starting; try again in a minute.",
            )
        })?;
    Ok(HttpResponse::Ok().json(body.answer(&reply)))
}

// ── Projects ────────────────────────────────────────────────────────────────

async fn project(req: HttpRequest, path: web::Path<String>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, false)?;
    let (p, perm) = find_project(&state, &c, &path, Permission::Read)?;
    let mut v = project_json(&state, &p, perm)?;
    v["members"] = json!(Projects::members(&state.store.project_members(p.id)?));
    Ok(HttpResponse::Ok().json(v))
}

/// The project a repository's issues are in. One who may write the
/// repository gets one made on first ask; a reader of a repository with no
/// issues yet gets 404.
async fn repo_project(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, false)?;
    let (repo, repo_perm) = crate::forge::api::find_repo(&state, &c, &path.0, &path.1)?;
    let p = match state.store.project_of_repo(repo.id)? {
        Some(p) => p,
        None if repo_perm >= Permission::Write => {
            super::adopt::project_for_repo(&state.store, &repo)?
        }
        None => return Err(Fail::not_found("project")),
    };
    let perm = state.store.project_permission(&c, &p)?;
    Rights::sees(perm, Permission::Read, "project")?;
    Ok(HttpResponse::Ok().json(project_json(&state, &p, perm)?))
}

async fn create_project(
    req: HttpRequest,
    body: web::Json<ProjectFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let name = body.new_name()?;
    let key = match body.new_key()? {
        Some(key) => key,
        None => state.store.free_project_key(&Keys::for_name(name))?,
    };
    let repo = match body.new_repo()? {
        None => None,
        Some((owner, name)) => {
            let repo = state
                .store
                .repo(owner, name)?
                .ok_or_else(|| Fail::bad("No such repository."))?;
            Rights::link(state.store.permission_of(&c, &repo)?)?;
            Some(repo)
        }
    };
    let p = state.store.create_project(
        &key,
        name,
        body.description.as_deref().unwrap_or(""),
        body.color.as_deref().unwrap_or(""),
        body.visibility.as_deref().unwrap_or("private"),
        me(&c).map(|u| u.id),
    )?;
    if let Some(repo) = repo {
        state.store.link_repo(p.id, repo.id, true)?;
    }
    let perm = state.store.project_permission(&c, &p)?;
    Ok(HttpResponse::Created().json(project_json(&state, &p, perm)?))
}

async fn edit_project(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<ProjectFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let (p, _) = find_project(&state, &c, &path, Permission::Admin)?;
    body.check_edit()?;
    let lead = match &body.lead {
        Patch::Keep => Patch::Keep,
        Patch::Clear => Patch::Clear,
        Patch::Set(l) => Patch::Set(
            state
                .store
                .user(l)?
                .ok_or_else(|| Fail::bad(format!("There is no one called {l}.")))?
                .id,
        ),
    };
    state.store.update_project(p.id, &body.edit(lead))?;
    let p = state
        .store
        .project_by_id(p.id)?
        .ok_or_else(|| Fail::not_found("project"))?;
    let perm = state.store.project_permission(&c, &p)?;
    Ok(HttpResponse::Ok().json(project_json(&state, &p, perm)?))
}

async fn put_member(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    body: web::Json<MemberRole>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let (p, _) = find_project(&state, &c, &path.0, Permission::Admin)?;
    let role = body.permission()?;
    let u = state
        .store
        .user(&path.1)?
        .ok_or_else(|| Fail::not_found("account"))?;
    state.store.set_project_member(p.id, u.id, Some(role))?;
    Ok(HttpResponse::NoContent().finish())
}

async fn delete_member(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let (p, _) = find_project(&state, &c, &path.0, Permission::Admin)?;
    let u = state
        .store
        .user(&path.1)?
        .ok_or_else(|| Fail::not_found("account"))?;
    state.store.set_project_member(p.id, u.id, None)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn link_repo(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    state: web::Data<State>,
) -> Answer {
    link(&req, &path, &state, true)
}

async fn unlink_repo(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    state: web::Data<State>,
) -> Answer {
    link(&req, &path, &state, false)
}

fn link(
    req: &HttpRequest,
    path: &web::Path<(String, String, String)>,
    state: &web::Data<State>,
    on: bool,
) -> Answer {
    let c = caller(req, state, true)?;
    let (p, _) = find_project(state, &c, &path.0, Permission::Admin)?;
    let repo = state
        .store
        .repo(&path.1, &path.2)?
        .ok_or_else(|| Fail::not_found("repository"))?;
    Rights::link(state.store.permission_of(&c, &repo)?)?;
    state.store.link_repo(p.id, repo.id, on)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn add_state(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<StateFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let (p, _) = find_project(&state, &c, &path, Permission::Admin)?;
    let (name, category) = body.new_state()?;
    let id = state
        .store
        .add_state(p.id, &name, category, body.color.as_deref().unwrap_or(""))?;
    Ok(HttpResponse::Created().json(json!({ "id": id })))
}

fn state_project(state: &State, c: &Caller, id: i64) -> Result<Project, Fail> {
    let pid: i64 = state
        .store
        .conn()
        .query_row(
            "SELECT project_id FROM workflow_states WHERE id = ?1",
            [id],
            |r| r.get(0),
        )
        .map_err(|_| Fail::not_found("state"))?;
    let p = state
        .store
        .project_by_id(pid)?
        .ok_or_else(|| Fail::not_found("state"))?;
    Rights::workflow(state.store.project_permission(c, &p)?)?;
    Ok(p)
}

async fn edit_state(
    req: HttpRequest,
    path: web::Path<i64>,
    body: web::Json<StateFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    state_project(&state, &c, *path)?;
    let name = body.changed_name()?;
    state
        .store
        .update_state(*path, name.as_deref(), body.color.as_deref(), body.position)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn delete_state(
    req: HttpRequest,
    path: web::Path<i64>,
    query: web::Query<StateFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let p = state_project(&state, &c, *path)?;
    let flow = state.store.workflow(p.id)?;
    let into = query.heir(&flow, *path)?;
    state.store.delete_state(*path, into.id)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn add_label(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<LabelFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let (p, _) = find_project(&state, &c, &path, Permission::Write)?;
    let name = body.new_name()?;
    let id = state
        .store
        .ensure_label(p.id, &name, body.color.as_deref().unwrap_or(""))?;
    if body.says_more() {
        state
            .store
            .update_label(id, None, body.color.as_deref(), body.description.as_deref())?;
    }
    Ok(HttpResponse::Created().json(json!({ "id": id })))
}

fn label_project(state: &State, c: &Caller, id: i64) -> Result<Project, Fail> {
    let pid: i64 = state
        .store
        .conn()
        .query_row(
            "SELECT project_id FROM project_labels WHERE id = ?1",
            [id],
            |r| r.get(0),
        )
        .map_err(|_| Fail::not_found("label"))?;
    let p = state
        .store
        .project_by_id(pid)?
        .ok_or_else(|| Fail::not_found("label"))?;
    let held = state.store.project_permission(c, &p)?;
    Rights::sees(held, Permission::Write, "label")?;
    Ok(p)
}

async fn edit_label(
    req: HttpRequest,
    path: web::Path<i64>,
    body: web::Json<LabelFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    label_project(&state, &c, *path)?;
    let name = body.changed_name()?;
    state.store.update_label(
        *path,
        name.as_deref(),
        body.color.as_deref(),
        body.description.as_deref(),
    )?;
    Ok(HttpResponse::NoContent().finish())
}

async fn delete_label(req: HttpRequest, path: web::Path<i64>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, true)?;
    label_project(&state, &c, *path)?;
    state.store.delete_label(*path)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn add_cycle(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<CycleFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let (p, _) = find_project(&state, &c, &path, Permission::Write)?;
    let (starts, ends) = body.new_days()?;
    let cycle = state.store.add_cycle(
        p.id,
        body.name.as_deref().unwrap_or("").trim(),
        starts,
        ends,
    )?;
    Ok(HttpResponse::Created().json(cycle))
}

fn cycle_project(state: &State, c: &Caller, id: i64) -> Result<super::store::Cycle, Fail> {
    let cy = state
        .store
        .cycle(id)?
        .ok_or_else(|| Fail::not_found("cycle"))?;
    let p = state
        .store
        .project_by_id(cy.project_id)?
        .ok_or_else(|| Fail::not_found("cycle"))?;
    let held = state.store.project_permission(c, &p)?;
    Rights::sees(held, Permission::Write, "cycle")?;
    Ok(cy)
}

async fn edit_cycle(
    req: HttpRequest,
    path: web::Path<i64>,
    body: web::Json<CycleFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, true)?;
    let cy = cycle_project(&state, &c, *path)?;
    body.check_edit(&cy)?;
    state.store.update_cycle(
        *path,
        body.name.as_deref(),
        body.starts.as_deref(),
        body.ends.as_deref(),
    )?;
    Ok(HttpResponse::NoContent().finish())
}

async fn delete_cycle(req: HttpRequest, path: web::Path<i64>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, true)?;
    cycle_project(&state, &c, *path)?;
    state.store.delete_cycle(*path)?;
    Ok(HttpResponse::NoContent().finish())
}

// ── Views and the inbox ─────────────────────────────────────────────────────

fn person(c: &Caller) -> Result<&User, Fail> {
    me(c).ok_or_else(|| Fail::bad("Views and the inbox are a person's."))
}

async fn views(req: HttpRequest, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, false)?;
    Ok(HttpResponse::Ok().json(state.store.views_for(person(&c)?.id)?))
}

async fn save_view(
    req: HttpRequest,
    body: web::Json<ViewFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, false)?;
    let u = person(&c)?;
    let name = body.new_name()?;
    let query = body.new_query();
    let id = state
        .store
        .save_view(None, u.id, &body.new_spec(&name, &query))?;
    let (view, _) = state
        .store
        .view(id)?
        .ok_or_else(|| Fail::not_found("view"))?;
    Ok(HttpResponse::Created().json(view))
}

async fn update_view(
    req: HttpRequest,
    path: web::Path<i64>,
    body: web::Json<ViewFields>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, false)?;
    let u = person(&c)?;
    let name = body.check()?;
    let (old, owner) = state
        .store
        .view(*path)?
        .ok_or_else(|| Fail::not_found("view"))?;
    if owner != u.id {
        return Err(Fail::forbidden("Only who saved a view may change it."));
    }
    let query = body.changed_query(&old);
    state.store.save_view(
        Some(old.id),
        u.id,
        &body.changed_spec(&old, name.as_deref(), &query),
    )?;
    let (view, _) = state
        .store
        .view(old.id)?
        .ok_or_else(|| Fail::not_found("view"))?;
    Ok(HttpResponse::Ok().json(view))
}

async fn delete_view(req: HttpRequest, path: web::Path<i64>, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, false)?;
    let u = person(&c)?;
    let (_, owner) = state
        .store
        .view(*path)?
        .ok_or_else(|| Fail::not_found("view"))?;
    if owner != u.id {
        return Err(Fail::forbidden("Only who saved a view may remove it."));
    }
    state.store.delete_view(*path)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn inbox(req: HttpRequest, state: web::Data<State>) -> Answer {
    let c = caller(&req, &state, false)?;
    let u = person(&c)?;
    let base = base(&state);
    let mut items = Vec::new();
    for item in state.store.inbox(u.id, 200)? {
        // An issue of a project the person lost sight of is left out.
        let Some(t) = state.store.ticket_by_id(item.ticket_id)? else {
            continue;
        };
        let Some(p) = state.store.project_by_id(t.project_id)? else {
            continue;
        };
        if state.store.project_permission(&c, &p)? < Permission::Read {
            continue;
        }
        items.push(Issues { base: &base }.inbox(&item, &t));
    }
    Ok(HttpResponse::Ok().json(json!({ "items": items, "unread": state.store.unread(u.id)? })))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ReadMark {
    /// Leave out for all of them.
    ids: Option<Vec<i64>>,
    /// `false` marks them unread again.
    read: Option<bool>,
}

async fn read_inbox(
    req: HttpRequest,
    body: web::Json<ReadMark>,
    state: web::Data<State>,
) -> Answer {
    let c = caller(&req, &state, false)?;
    let u = person(&c)?;
    state
        .store
        .mark_read(u.id, body.ids.as_deref(), body.read.unwrap_or(true))?;
    Ok(HttpResponse::Ok().json(json!({ "unread": state.store.unread(u.id)? })))
}
