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

use super::db::{Repo, User, Visibility};
use super::server::State;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Where the box clones from, unless `$LOSOS_REPOS_SEED_URL` says otherwise
/// (tests point it at a local repository).
pub const UPSTREAM: &str = "https://github.com/dasmatus/losos.git";
/// The repository's name under the first person.
pub const REPO_NAME: &str = "losos";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Record {
    pub url: String,
    pub name: String,
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub cloned: bool,
    #[serde(default)]
    pub assigned: bool,
    #[serde(default)]
    pub error: Option<String>,
}

impl Record {
    fn fresh(url: &str) -> Record {
        Record {
            url: url.to_string(),
            name: REPO_NAME.to_string(),
            owner: None,
            cloned: false,
            assigned: false,
            error: None,
        }
    }
}

/// What the pages show: the record plus the live remote and whether a
/// fetch has landed.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Status {
    pub url: String,
    pub name: String,
    pub owner: Option<String>,
    pub cloned: bool,
    pub assigned: bool,
    pub error: Option<String>,
    pub origin: Option<String>,
    pub fetched: Option<String>,
    /// `waiting` (cloned, no owner yet), `ready`, `failed`, or `missing`.
    pub sync: String,
}

/// Clone `dasmatus/losos` if needed and give it to the first local person
/// when they exist. Failures are recorded, never fatal: the box still
/// serves. Idempotent.
pub fn ensure(state: &State) {
    ensure_from(state, &upstream());
}

/// Whether this service was asked to seed the box. The unit sets
/// `LOSOS_REPOS_SEED_URL`; a test that starts `losos-repos` does not, so it never
/// fetches the upstream repository.
pub fn configured() -> bool {
    std::env::var("LOSOS_REPOS_SEED_URL")
        .or_else(|_| std::env::var("LOSOS_GIT_SEED_URL"))
        .ok()
        .is_some_and(|url| !url.trim().is_empty())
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
    let mut rec = load(state).unwrap_or_else(|| Record::fresh(url));
    rec.url = url.to_string();
    rec.name = REPO_NAME.to_string();

    if rec.assigned {
        if let Some(owner) = rec.owner.as_deref() {
            if state.store.repo(owner, REPO_NAME)?.is_some() {
                rec.error = None;
                rec.cloned = true;
                save(state, &rec)?;
                return Ok(());
            }
        }
        rec.assigned = false;
    }

    let owner = state.store.first_local_user()?;
    let pending = pending_path(state);
    let dest = owner
        .as_ref()
        .map(|u| state.config.repo_path(&u.login, REPO_NAME));

    if !cloned(&pending) && dest.as_ref().is_none_or(|p| !cloned(p)) {
        let target = dest.clone().unwrap_or(pending.clone());
        tracing::info!(from = url, to = %target.display(), "cloning dasmatus/losos");
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if target.exists() {
            let _ = std::fs::remove_dir_all(&target);
        }
        state.git.clone_bare_from(url, &target)?;
        rec.cloned = true;
        rec.error = None;
        save(state, &rec)?;
    } else {
        rec.cloned = true;
    }

    let Some(user) = owner else {
        rec.assigned = false;
        rec.owner = None;
        rec.error = None;
        save(state, &rec)?;
        return Ok(());
    };

    let dest = dest.expect("a person has a destination");
    if cloned(&pending) && !cloned(&dest) {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::rename(&pending, &dest)?;
        // Moved in from outside `repositories/`, where the hook does not
        // reach: its speedrun store is made now.
        if let Err(e) = super::store::Stores(&state.config).import(&dest) {
            tracing::warn!(error = %e, "the seed's speedrun store waits for the next start");
        }
    }
    if !cloned(&dest) {
        anyhow::bail!("the seed clone is missing");
    }

    let repo = match state.store.repo(&user.login, REPO_NAME)? {
        Some(r) => r,
        None => {
            let branch = default_branch(state, &dest);
            let repo = state.store.create_repo(
                user.id,
                REPO_NAME,
                "The LosOS source, cloned onto this box.",
                Visibility::Private,
                &branch,
                None,
            )?;
            let _ = super::server::clear_hooks(&dest);
            let _ = state.git.configure(&dest);
            repo
        }
    };
    let _ = state.git.set_origin(&dest, url);
    rec.owner = Some(user.login.clone());
    rec.assigned = true;
    rec.cloned = true;
    rec.error = None;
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
    let fetched = fetched_at(&dir);
    let sync = if rec.error.is_some() {
        "failed"
    } else if rec.assigned {
        "ready"
    } else if rec.cloned {
        "waiting"
    } else {
        "missing"
    }
    .to_string();
    Status {
        url: rec.url,
        name: rec.name,
        owner: rec.owner,
        cloned: rec.cloned,
        assigned: rec.assigned,
        error: rec.error,
        origin,
        fetched,
        sync,
    }
}

/// The seed repository, when it has been given to someone.
pub fn assigned_repo(state: &State) -> anyhow::Result<Option<(User, Repo)>> {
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
    std::env::var("LOSOS_REPOS_SEED_URL")
        .or_else(|_| std::env::var("LOSOS_GIT_SEED_URL"))
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| UPSTREAM.to_string())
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
    state
        .git
        .run(repo, &["symbolic-ref", "--short", "HEAD"])
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "main".to_string())
}

fn fetched_at(repo: &Path) -> Option<String> {
    let meta = std::fs::metadata(repo.join("FETCH_HEAD")).ok()?;
    let secs = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(chrono_like(secs))
}

fn chrono_like(secs: u64) -> String {
    // RFC 3339 to the second, UTC, without pulling chrono in.
    let t = secs;
    let days = t / 86400;
    let rem = t % 86400;
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;
    let (year, month, day) = civil_from_days(days as i64);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    // Howard Hinnant's civil-from-days, shifted from Unix epoch.
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i32 + era as i32 * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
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
mod tests {
    use super::*;
    use crate::forge::db::Store;
    use crate::forge::gitcmd::{Git, Signature};
    use crate::forge::reviewer::worker::Handle;
    use crate::forge::{matrix, Config};

    fn box_at(dir: &Path) -> State {
        std::fs::create_dir_all(dir).unwrap();
        State {
            config: Config {
                state_dir: dir.to_path_buf(),
                git: PathBuf::from("git"),
                speedrun: None,
                require_sign_in: false,
                default_private: true,
                push_create: false,
                base_path: "/repos".into(),
                matrix: matrix::MatrixConfig::default(),
            },
            store: Store::open(&dir.join("git.db")).unwrap(),
            git: Git::new("git", dir),
            admin_hash: "x".into(),
            reviewer: Handle::from_env(),
        }
    }

    fn source_repo(dir: &Path) -> PathBuf {
        let src = dir.join("upstream");
        let git = Git::new("git", dir);
        git.init_bare(&src, "main").unwrap();
        git.initial_commit(
            &src,
            "main",
            "# LosOS\n",
            &Signature {
                name: "Matus".into(),
                email: "matus@localhost".into(),
            },
        )
        .unwrap();
        src
    }

    #[test]
    fn a_clone_waits_for_the_first_person_then_is_theirs() {
        let dir = std::env::temp_dir().join(format!("losos-seed-{}-a", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = source_repo(&dir);
        let url = src.to_string_lossy().into_owned();
        let state = box_at(&dir.join("box"));

        ensure_from(&state, &url);
        let st = status(&state);
        assert!(st.cloned, "{st:?}");
        assert!(!st.assigned);
        assert_eq!(st.sync, "waiting");
        assert!(st.owner.is_none());
        assert!(assigned_repo(&state).unwrap().is_none());
        assert!(cloned(&pending_path(&state)));

        state.store.ensure_user("eva", "Eva Novak", "").unwrap();
        ensure_from(&state, &url);
        let st = status(&state);
        assert_eq!(st.owner.as_deref(), Some("eva"));
        assert!(st.assigned);
        assert_eq!(st.sync, "ready");
        assert_eq!(st.name, "losos");
        let (user, repo) = assigned_repo(&state).unwrap().unwrap();
        assert_eq!(user.login, "eva");
        assert_eq!(repo.name, "losos");
        assert_eq!(repo.owner, "eva");
        let dest = state.config.repo_path("eva", "losos");
        assert!(cloned(&dest));
        assert!(!cloned(&pending_path(&state)));
        assert_eq!(
            state.git.origin_url(&dest).as_deref(),
            Some(src.to_string_lossy().as_ref())
        );

        ensure_from(&state, &url);
        assert_eq!(status(&state).owner.as_deref(), Some("eva"));
        assert_eq!(state.store.repos_of(user.id).unwrap().len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_person_already_there_gets_the_clone_at_once() {
        let dir = std::env::temp_dir().join(format!("losos-seed-{}-b", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = source_repo(&dir);
        let url = src.to_string_lossy().into_owned();
        let state = box_at(&dir.join("box"));
        state.store.ensure_user("matus", "Matus", "").unwrap();
        ensure_from(&state, &url);
        let st = status(&state);
        assert_eq!(st.owner.as_deref(), Some("matus"));
        assert!(st.assigned && st.cloned);
        assert_eq!(st.sync, "ready");
        assert!(cloned(&state.config.repo_path("matus", "losos")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_remote_person_is_not_the_owner() {
        let s = Store::in_memory().unwrap();
        s.ensure_remote_user("@eva:kitchenbox.local", "Eva")
            .unwrap();
        assert!(s.first_local_user().unwrap().is_none());
        s.ensure_user("jana", "Jana", "").unwrap();
        assert_eq!(s.first_local_user().unwrap().unwrap().login, "jana");
    }
}
