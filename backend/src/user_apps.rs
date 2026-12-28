//! The owner's own apps: small React apps kept on the box, with their data.
//!
//! An app is one JSX source (`app.jsx`) that the box compiles once, when it
//! is saved (`crate::jsx`), into the script the app frame runs. The builder
//! writes the first version from the owner's description; the owner can
//! change it by hand or ask the builder again. Nothing in an app runs on the
//! box itself: the script runs in the person's browser, in a sandboxed frame
//! (`admin-ui/app/public/app-frame/`), and reaches the box only through the
//! admin page, which asks this module for the app's data. So an app gets no
//! process, no port and no privilege, and needs no runtime of its own.
//!
//! # Data
//!
//! Each app keeps its own data in one JSON document beside the list of apps:
//! named collections of objects (`useCollection` in the frame) and named
//! values (`useStored`). Everyone who may open the app shares its data, as a
//! family shares a shopping list. Every write is one operation ([`DataOp`])
//! applied under lososd's lock and saved atomically, and the limits
//! ([`Limit`]) keep one app from filling `/persist`. Those rules are
//! `losos_documents_core::user_apps`; the commands are here.

use losos_documents_core::user_apps::Invalid;
use losos_states::State;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::losos::Losos;

pub use losos_documents_core::user_apps::{AppData, DataOp, Draft, Limit, Name};

/// One app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(name, summary, prompt, source, code))]
pub struct UserApp {
    id: String,
    name: String,
    #[serde(default)]
    summary: Option<String>,
    /// What the owner asked the builder for, when the builder wrote it.
    #[serde(default)]
    prompt: Option<String>,
    /// The JSX the owner keeps and edits.
    source: String,
    /// The script the frame runs, compiled from `source`.
    code: String,
    #[serde(rename = "createdAt")]
    created_at: u64,
    #[serde(rename = "updatedAt")]
    updated_at: u64,
    /// Its repository on LosOS Repos and how that stands (`crate::app_repo`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    repo: Option<crate::app_repo::RepoState>,
}

/// Every app, in the order they were made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(apps))]
pub struct UserApps {
    #[serde(default)]
    apps: Vec<UserApp>,
    #[serde(default = "one", rename = "nextId")]
    next_id: u64,
}

fn one() -> u64 {
    1
}

impl Default for UserApps {
    fn default() -> Self {
        UserApps {
            apps: Vec::new(),
            next_id: 1,
        }
    }
}

fn invalid<T>(message: impl Into<String>) -> anyhow::Result<T> {
    Err(anyhow::Error::new(Invalid::new(message.into())))
}

fn listed(app: &UserApp) -> Value {
    json!({
        "id": app.id,
        "name": app.name,
        "summary": app.summary,
        "createdAt": app.created_at,
        "updatedAt": app.updated_at,
    })
}

/// `GET /api/user-apps`: the apps, without their code.
pub(crate) fn cmd_list<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    let apps = l.load_user_apps()?;
    Ok(json!({
        "apps": apps.apps.iter().map(listed).collect::<Vec<_>>(),
        "limits": Limit::shown(),
    }))
}

/// `GET /api/user-apps/{id}`: one app with its source and its script.
pub(crate) fn cmd_get<L: Losos>(l: &mut L, id: &str) -> anyhow::Result<Option<Value>> {
    let apps = l.load_user_apps()?;
    Ok(apps
        .apps
        .iter()
        .find(|a| a.id == id)
        .map(|app| json!({ "app": app })))
}

/// `POST /api/user-apps/check`: what [`crate::jsx::check`] says of a source,
/// and the script it makes. Saves nothing.
pub(crate) fn cmd_check(source: &str) -> anyhow::Result<Value> {
    Draft::check_size(source)?;
    let checked = crate::jsx::check(source);
    Ok(json!({ "code": checked.code(), "problems": checked.problems() }))
}

/// What a save or a pushed version must pass: a name, a size, and a source
/// that compiles. The sentence is what the owner reads.
fn validate(name: &str, source: &str) -> Result<crate::jsx::Checked, String> {
    Draft::check(name, source).map_err(Invalid::into_reason)?;
    let checked = crate::jsx::check(source);
    if checked.code().is_none() {
        let first = checked.problems().first().cloned().unwrap_or_default();
        return Err(format!("the app does not compile. {first}"));
    }
    Ok(checked)
}

/// `POST /api/user-apps`: add an app, or save a new version of the one the
/// draft's id names. The source must compile; problems that would show only
/// when it runs are saved with it and returned, so the owner sees them.
/// # Errors
/// When the source does not compile or the app cannot be saved.
pub fn cmd_put<L: Losos>(l: &mut L, draft: &Draft) -> anyhow::Result<Value> {
    let name = draft.name().trim();
    let checked = match validate(name, draft.source()) {
        Ok(c) => c,
        Err(sentence) => return invalid(sentence),
    };
    let code = checked.code().clone().unwrap_or_default();
    let summary = draft
        .summary()
        .as_deref()
        .and_then(crate::builder::Summary::clean)
        .map(|s| s.chars().take(Limit::SummaryChars.size()).collect());
    let prompt = draft
        .prompt()
        .as_ref()
        .map(|p| crate::builder::Limit::PromptChars.cut(p));
    let now = l.now();
    let mut apps = l.load_user_apps()?;
    let app = if let Some(id) = draft.id() {
        let Some(existing) = apps.apps.iter_mut().find(|a| &a.id == id) else {
            return invalid("there is no app with that id on this box");
        };
        existing.name = name.to_string();
        existing.source.clone_from(draft.source());
        existing.code = code;
        if summary.is_some() {
            existing.summary = summary;
        }
        if prompt.is_some() {
            existing.prompt = prompt;
        }
        existing.updated_at = now;
        existing.clone()
    } else {
        let most = Limit::Apps.size();
        if apps.apps.len() >= most {
            return invalid(format!("this box keeps at most {most} apps"));
        }
        let app = UserApp {
            id: format!("u{}", apps.next_id),
            name: name.to_string(),
            summary,
            prompt,
            source: draft.source().clone(),
            code,
            created_at: now,
            updated_at: now,
            repo: None,
        };
        apps.next_id += 1;
        apps.apps.push(app.clone());
        app
    };
    l.save_user_apps(&apps)?;
    // The version goes into the app's repository now; LosOS Repos gets it on
    // the next sync, which the HTTP layer asks for at once. A commit that
    // fails costs the history one step, not the save: the next sync commits
    // whatever the app is then.
    if let Err(e) = commit_save(l, &app, checked.problems()) {
        tracing::warn!(app = %app.id, error = ?e, "could not commit the app's version");
    }
    Ok(json!({ "app": app, "problems": checked.problems() }))
}

/// `DELETE /api/user-apps/{id}`: the app and its data. Idempotent.
/// # Errors
/// When the app or its data cannot be removed.
pub fn cmd_delete<L: Losos>(l: &mut L, id: &str) -> anyhow::Result<Value> {
    if !Name::new(id).is_app_id() {
        return invalid("that is not an app id");
    }
    let mut apps = l.load_user_apps()?;
    let before = apps.apps.len();
    apps.apps.retain(|a| a.id != id);
    let deleted = apps.apps.len() != before;
    if deleted {
        l.save_user_apps(&apps)?;
        l.remove_app_data(id)?;
        // The copy beside the list; the repository on LosOS Repos is the
        // owner's to delete (`crate::app_repo`).
        l.app_repo_remove(id)?;
    }
    Ok(json!({ "deleted": deleted }))
}

// ── Each app's repository ──────────────────────────────────────────────────

/// Commit a save to the app's repository: its first version gets the README.
fn commit_save<L: Losos>(l: &mut L, app: &UserApp, problems: &[String]) -> anyhow::Result<()> {
    let first = l.app_repo_head(&app.id)?.is_none();
    let version = crate::app_repo::AppVersion::of(app);
    let (subject, body) = version.save_message(first, problems);
    let files = version.commit_files(first);
    l.app_repo_commit(&app.id, &files, &subject, &body)?;
    Ok(())
}

/// Keep every app's repository in step with LosOS Repos (`crate::app_repo`):
/// commit each app, push what is missing, and take a clone's push once it
/// passes a save's checks. Runs every half minute and after each save.
/// # Errors
/// When the list cannot be read or an app's repository cannot be kept.
pub fn cmd_sync<L: Losos>(l: &mut L) -> anyhow::Result<Value> {
    let mut apps = l.load_user_apps()?;
    let remote = l
        .config_repo()
        .filter(super::config_repo::RepoConfig::via_server);
    let mut taken: Option<Vec<String>> = None;
    let mut changed = false;
    for app in &mut apps.apps {
        let before = app.clone();
        if let Err(e) = sync_one(l, app, remote.as_ref(), &mut taken) {
            let name = app.repo.as_ref().and_then(|r| r.name().clone());
            let detail = if let Some(not_up) = e.downcast_ref::<crate::config_repo::NotUp>() {
                format!("{}. The box tries again in half a minute.", not_up.value())
            } else {
                tracing::warn!(app = %app.id, error = ?e, "could not sync the app's repository");
                format!("The box could not sync it with LosOS Repos: {e}")
            };
            app.repo = Some(crate::app_repo::RepoState::new(name, State::Local, detail));
        }
        changed |= *app != before;
    }
    if changed {
        l.save_user_apps(&apps)?;
    }
    Ok(json!({
        "apps": apps
            .apps
            .iter()
            .map(|a| json!({ "id": a.id, "repo": a.repo.as_ref().map(crate::app_repo::RepoState::view) }))
            .collect::<Vec<_>>(),
    }))
}

fn sync_one<L: Losos>(
    l: &mut L,
    app: &mut UserApp,
    remote: Option<&crate::config_repo::RepoConfig>,
    taken: &mut Option<Vec<String>>,
) -> anyhow::Result<()> {
    use crate::app_repo::{AppVersion, Plan, RepoState};

    // The box's own copy first: an app from before its repository, or one a
    // failed commit left behind, gets its version now.
    let first = l.app_repo_head(&app.id)?.is_none();
    let version = AppVersion::of(app);
    let (subject, body) = version.sync_message(first);
    let files = version.commit_files(first);
    l.app_repo_commit(&app.id, &files, &subject, &body)?;

    let Some(remote) = remote else {
        app.repo = Some(RepoState::new(
            None,
            State::Local,
            "LosOS Repos is off on this box, so the app's versions are kept on the box only.",
        ));
        return Ok(());
    };
    let name = if let Some(name) = app.repo.as_ref().and_then(|r| r.name().clone()) {
        name
    } else {
        let full = make_repo(l, app, remote, taken)?;
        app.repo = Some(RepoState::new(Some(full.clone()), State::Local, ""));
        full
    };
    let url = format!("{}/{name}.git", remote.git_url().trim_end_matches('/'));
    let local = l
        .app_repo_head(&app.id)?
        .ok_or_else(|| anyhow::anyhow!("the app's repository has no commit after one was made"))?;
    let fetched = l.app_repo_fetch(&app.id, &url)?;
    let (remote_ahead, local_ahead) = match fetched.as_deref() {
        Some(r) if r != local => (
            l.app_repo_is_ancestor(&app.id, &local, r)?,
            l.app_repo_is_ancestor(&app.id, r, &local)?,
        ),
        _ => (false, false),
    };
    let was = app.repo.clone();
    let state = match Plan::of(&local, fetched.as_deref(), remote_ahead, local_ahead) {
        // A refusal stays on the page until the next version lands.
        Plan::Nothing => match was {
            Some(r) if *r.state() == State::Refused => r,
            _ => RepoState::new(Some(name), State::Synced, ""),
        },
        Plan::Push => {
            l.app_repo_push(&app.id, &url)?;
            RepoState::new(Some(name), State::Synced, "")
        }
        Plan::Diverged => RepoState::new(
            Some(name),
            State::Diverged,
            "The box and LosOS Repos each have a version the other lacks. Pull, merge and push, and the box takes the merge.",
        ),
        Plan::Take(sha) => take(l, app, &sha, &url, name)?,
    };
    app.repo = Some(state);
    Ok(())
}

/// Pick the repository's name and make it on LosOS Repos, private.
fn make_repo<L: Losos>(
    l: &mut L,
    app: &UserApp,
    remote: &crate::config_repo::RepoConfig,
    taken: &mut Option<Vec<String>>,
) -> anyhow::Result<String> {
    use crate::config_repo::{Answer, GitOp, NotUp};

    if taken.is_none() {
        crate::losos::ensure_owner(l, remote)?;
        let (status, body) = l.git_request(&GitOp::ListRepos {
            login: remote.owner().clone(),
        })?;
        let names = match Answer::read(status, &body) {
            Answer::Ok(Value::Array(repos)) => repos
                .iter()
                .filter_map(|r| r.get("name").and_then(Value::as_str))
                .map(str::to_string)
                .collect(),
            Answer::Ok(_) => Vec::new(),
            Answer::Missing => {
                return Err(
                    NotUp::new("The owner's account on LosOS Repos is not made yet".into()).into(),
                )
            }
            Answer::Exists | Answer::Refused { .. } => {
                anyhow::bail!("LosOS Repos would not list the owner's repositories ({status})")
            }
        };
        *taken = Some(names);
    }
    let names = taken.as_mut().expect("filled above");
    let short = crate::app_repo::RepoName::of(&app.name, names);
    let (status, body) = l.git_request(&GitOp::EnsureAppRepo {
        owner: remote.owner().clone(),
        name: short.clone(),
    })?;
    match Answer::read(status, &body) {
        Answer::Ok(_) | Answer::Exists => {}
        Answer::Missing => {
            return Err(
                NotUp::new("The owner's account on LosOS Repos is not made yet".into()).into(),
            )
        }
        Answer::Refused { status, message } => {
            anyhow::bail!("LosOS Repos would not make the repository ({status}): {message}")
        }
    }
    names.push(short.clone());
    Ok(format!("{}/{short}", remote.owner()))
}

/// A clone pushed ahead: check its version and run it, or put the app back
/// in a commit of its own that says why, so the branch stays one line.
fn take<L: Losos>(
    l: &mut L,
    app: &mut UserApp,
    sha: &str,
    url: &str,
    name: String,
) -> anyhow::Result<crate::app_repo::RepoState> {
    use crate::app_repo::{AppVersion, Kept, Pushed, RepoState};
    let source = l.app_repo_show(&app.id, sha, Kept::Source.as_str())?;
    let meta = l.app_repo_show(&app.id, sha, Kept::Meta.as_str())?;
    let verdict = Pushed::read(&AppVersion::of(app), source, meta).and_then(|pushed| {
        let trimmed = pushed.name().trim().to_string();
        validate(&trimmed, pushed.source()).map(|checked| (pushed, trimmed, checked))
    });
    l.app_repo_set_head(&app.id, sha)?;
    match verdict {
        Ok((pushed, trimmed, checked)) => {
            app.name = trimmed;
            app.summary = pushed
                .summary()
                .as_deref()
                .and_then(crate::builder::Summary::clean)
                .map(|s| s.chars().take(Limit::SummaryChars.size()).collect());
            app.prompt = pushed
                .prompt()
                .as_ref()
                .map(|p| crate::builder::Limit::PromptChars.cut(p));
            app.source.clone_from(pushed.source());
            app.code = checked.code().clone().unwrap_or_default();
            app.updated_at = l.now();
            tracing::info!(app = %app.id, sha, "took a version pushed to the app's repository");
            // The box writes losos-app.json its own way; when that differs
            // from what was pushed, it says so in a commit and pushes it.
            let version = AppVersion::of(app);
            let (subject, body) = version.sync_message(false);
            if l.app_repo_commit(&app.id, &version.files(), &subject, &body)?
                .is_some()
            {
                l.app_repo_push(&app.id, url)?;
            }
            Ok(RepoState::new(Some(name), State::Synced, ""))
        }
        Err(why) => {
            let version = AppVersion::of(app);
            let (subject, body) = version.refused_message(sha, &why);
            l.app_repo_commit(&app.id, &version.files(), &subject, &body)?;
            l.app_repo_push(&app.id, url)?;
            let short: String = sha.chars().take(7).collect();
            Ok(RepoState::new(
                Some(name),
                State::Refused,
                format!("The version pushed as {short} was not taken: {why}"),
            ))
        }
    }
}

fn known<L: Losos>(l: &mut L, id: &str) -> anyhow::Result<bool> {
    Ok(Name::new(id).is_app_id() && l.load_user_apps()?.apps.iter().any(|a| a.id == id))
}

/// `GET /api/user-apps/{id}/data`: everything the app keeps, or `None` for
/// an app the box does not have.
/// # Errors
/// When the data exists but cannot be read.
pub fn cmd_data<L: Losos>(l: &mut L, id: &str) -> anyhow::Result<Option<Value>> {
    if !known(l, id)? {
        return Ok(None);
    }
    let data = l.load_app_data(id)?;
    Ok(Some(json!({
        "collections": data.collections(),
        "stored": data.stored(),
    })))
}

/// `POST /api/user-apps/{id}/data`: one write. Answers with what changed:
/// the object added or updated, or the collection or value as it now is.
/// `None` for an app the box does not have.
/// # Errors
/// When the write is refused or cannot be saved.
pub fn cmd_data_op<L: Losos>(l: &mut L, id: &str, op: &DataOp) -> anyhow::Result<Option<Value>> {
    if !known(l, id)? {
        return Ok(None);
    }
    let mut data = l.load_app_data(id)?;
    let answer = data.apply(op, l.now())?;
    l.save_app_data(id, &data)?;
    Ok(Some(answer))
}

#[cfg(test)]
mod tests;
