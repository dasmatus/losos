//! The LosOS source, cloned into LosOS Repos the first time the box starts.
//!
//! `dasmatus/losos` is the box's own tree. A fresh appliance should already
//! hold a copy under LosOS Repos, owned by the first person made on the box,
//! with GitHub as `origin` so Settings can show the remote and whether the
//! copy is in step. The clone is idempotent: a second start, a restored
//! backup, or a person made after the clone, all leave one repository.
//!
//! Until that first person exists the bare clone sits beside the
//! repositories tree (`<state>/seed/losos.git`). The next `ensure` — at
//! start, when lososd makes the owner, or when they first sign in — moves
//! it under their name and records them as owner and administrator.

use super::db::Visibility;
use super::server::State;
use losos_forge_core::seed::{Record, Stamp, Status, Upstream};
use on_disk::OnDisk;
use std::path::{Path, PathBuf};

mod on_disk;

/// Clone `dasmatus/losos` if needed and give it to the first local person
/// when they exist. Failures are recorded, never fatal: the box still
/// serves. Idempotent.
pub fn ensure(state: &State) {
    ensure_from(state, &upstream());
}

/// Whether this service was asked to seed the box. The unit sets
/// `LOSOS_REPOS_SEED_URL`; a test that starts `losos-repos` does not, so it never
/// fetches the upstream repository.
pub(crate) fn configured() -> bool {
    Upstream::is_set(address().as_deref())
}

/// Where the unit has the box clone from (tests point it at a local
/// repository).
fn address() -> Option<String> {
    std::env::var("LOSOS_REPOS_SEED_URL")
        .or_else(|_| std::env::var("LOSOS_GIT_SEED_URL"))
        .ok()
}

fn ensure_from(state: &State, url: &str) {
    if let Err(e) = ensure_inner(state, url) {
        tracing::warn!(error = %e, "could not seed dasmatus/losos");
        let mut rec = load(state).unwrap_or_else(|| Record::fresh(url));
        rec.error = Some(e.to_string());
        let _ = save(state, &rec);
    }
}

fn ensure_inner(state: &State, url: &str) -> anyhow::Result<()> {
    let name = Upstream::repo_name();
    let mut rec = load(state).unwrap_or_else(|| Record::fresh(url));
    rec.aim(url);

    if let Some(owner) = rec.given_to() {
        if state.store.repo(owner, name)?.is_some() {
            rec.landed();
            return save(state, &rec);
        }
    }
    rec.assigned = false;

    let owner = state.store.first_local_user()?;
    let place = OnDisk {
        state,
        pending: pending_path(state),
        dest: owner
            .as_ref()
            .map(|user| state.config.repo_path(&user.login, name)),
    };
    if let Some(missing) = place.copies().missing() {
        place.fetch(url, missing)?;
        rec.landed();
        save(state, &rec)?;
    }
    rec.cloned = true;

    let (Some(user), Some(dest)) = (owner, place.dest.as_deref()) else {
        rec.wait();
        return save(state, &rec);
    };

    if place.copies().moves_in() {
        place.move_in(dest)?;
    }
    if !cloned(dest) {
        anyhow::bail!("the seed clone is missing");
    }

    let repo = if let Some(repo) = state.store.repo(&user.login, name)? {
        repo
    } else {
        let repo = state.store.create_repo(
            user.id,
            name,
            Upstream::description(),
            Visibility::Private,
            &default_branch(state, dest),
            None,
        )?;
        let _ = super::server::clear_hooks(dest);
        let _ = state.git.configure(dest);
        repo
    };
    let _ = state.git.set_origin(dest, url);
    rec.give(&user.login);
    save(state, &rec)?;
    tracing::info!(
        owner = user.login.as_str(),
        repo = repo.name.as_str(),
        "dasmatus/losos is on LosOS Repos"
    );
    Ok(())
}

/// The seed as the pages show it, including a missing clone.
pub fn status(state: &State) -> Status {
    let rec = load(state).unwrap_or_else(|| Record::fresh(&upstream()));
    let dir = rec
        .owner
        .as_deref()
        .map(|o| state.config.repo_path(o, &rec.name))
        .filter(|p| cloned(p))
        .unwrap_or_else(|| pending_path(state));
    let origin = if cloned(&dir) {
        state.git.origin_url(&dir).or_else(|| Some(rec.url.clone()))
    } else {
        None
    };
    Status::of(rec, origin, fetched_at(&dir))
}

/// The seed repository, when it has been given to someone.
#[cfg(test)]
pub(crate) fn assigned_repo(
    state: &State,
) -> anyhow::Result<Option<(super::db::User, super::db::Repo)>> {
    let Some(rec) = load(state) else {
        return Ok(None);
    };
    let Some(login) = rec.owner else {
        return Ok(None);
    };
    let Some(user) = state.store.user(&login)? else {
        return Ok(None);
    };
    Ok(state.store.repo(&login, &rec.name)?.map(|r| (user, r)))
}

fn upstream() -> String {
    Upstream::or_default(address())
}

fn pending_path(state: &State) -> PathBuf {
    state.config.state_dir.join("seed").join("losos.git")
}

fn record_path(state: &State) -> PathBuf {
    state.config.state_dir.join("seed.json")
}

fn cloned(path: &Path) -> bool {
    path.join("HEAD").is_file()
}

fn default_branch(state: &State, repo: &Path) -> String {
    let head = state.git.run(repo, &["symbolic-ref", "--short", "HEAD"]);
    Upstream::default_branch(head.ok().as_deref())
}

fn fetched_at(repo: &Path) -> Option<String> {
    let meta = std::fs::metadata(repo.join("FETCH_HEAD")).ok()?;
    let secs = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(Stamp::from_unix(secs))
}

fn load(state: &State) -> Option<Record> {
    let text = std::fs::read_to_string(record_path(state)).ok()?;
    serde_json::from_str(&text).ok()
}

fn save(state: &State, rec: &Record) -> anyhow::Result<()> {
    if let Some(parent) = record_path(state).parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(record_path(state), serde_json::to_vec_pretty(rec)?)?;
    Ok(())
}

#[cfg(test)]
mod tests;
