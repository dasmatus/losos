use super::*;
use crate::forge::db::Store;
use crate::forge::gitcmd::{Git, Signature};
use crate::forge::importing::Importing;
use crate::forge::pictures::linked::LinkedPictures;
use crate::forge::reviewer::worker::Handle;
use crate::forge::{matrix, Config, Outside};

fn box_at(dir: &Path) -> State {
    std::fs::create_dir_all(dir).unwrap();
    State::build()
        .config(Config {
            state_dir: dir.to_path_buf(),
            git: PathBuf::from("git"),
            speedrun: None,
            hooks: None,
            require_sign_in: false,
            default_private: true,
            push_create: false,
            base_path: "/repos".into(),
            matrix: matrix::MatrixConfig::default(),
            outside: Outside::default(),
        })
        .store(Store::open(&dir.join("git.db")).unwrap())
        .git(Git::new("git", dir))
        .admin_hash("x".into())
        .reviewer(Handle::from_env())
        .linked_pictures(LinkedPictures::default())
        .importing(Importing::default())
        .done()
}

fn source_repo(dir: &Path) -> PathBuf {
    let src = dir.join("upstream");
    let git = Git::new("git", dir);
    git.init_bare(&src, "main").unwrap();
    git.initial_commit(
        &src,
        "main",
        "# LosOS\n",
        &Signature::new("Matus".into(), "matus@localhost".into()),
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
    assert!(st.cloned(), "{st:?}");
    assert!(!st.assigned());
    assert_eq!(*st.sync(), "waiting");
    assert!(st.owner().is_none());
    assert!(assigned_repo(&state).unwrap().is_none());
    assert!(cloned(&pending_path(&state)));

    state.store().ensure_user("eva", "Eva Novak", "").unwrap();
    ensure_from(&state, &url);
    let st = status(&state);
    assert_eq!(st.owner().as_deref(), Some("eva"));
    assert!(st.assigned());
    assert_eq!(*st.sync(), "ready");
    assert_eq!(*st.name(), "losos");
    let (user, repo) = assigned_repo(&state).unwrap().unwrap();
    assert_eq!(*user.login(), "eva");
    assert_eq!(*repo.name(), "losos");
    assert_eq!(*repo.owner(), "eva");
    let dest = state.config().repo_path("eva", "losos");
    assert!(cloned(&dest));
    assert!(!cloned(&pending_path(&state)));
    assert_eq!(
        state.git().origin_url(&dest).as_deref(),
        Some(src.to_string_lossy().as_ref())
    );

    ensure_from(&state, &url);
    assert_eq!(status(&state).owner().as_deref(), Some("eva"));
    assert_eq!(state.store().repos_of(user.id()).unwrap().len(), 1);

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
    state.store().ensure_user("matus", "Matus", "").unwrap();
    ensure_from(&state, &url);
    let st = status(&state);
    assert_eq!(st.owner().as_deref(), Some("matus"));
    assert!(st.assigned() && st.cloned());
    assert_eq!(*st.sync(), "ready");
    assert!(cloned(&state.config().repo_path("matus", "losos")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_remote_person_is_not_the_owner() {
    let s = Store::in_memory().unwrap();
    s.ensure_remote_user("@eva:kitchenbox.local", "Eva")
        .unwrap();
    assert!(s.first_local_user().unwrap().is_none());
    s.ensure_user("jana", "Jana", "").unwrap();
    assert_eq!(*s.first_local_user().unwrap().unwrap().login(), "jana");
}

/// The seed repository, when it has been given to someone.
fn assigned_repo(
    state: &State,
) -> anyhow::Result<Option<(crate::forge::db::User, crate::forge::db::Repo)>> {
    let Some(rec) = KeptState::load(state) else {
        return Ok(None);
    };
    let Some(login) = rec.owner() else {
        return Ok(None);
    };
    let Some(user) = state.store().user(login)? else {
        return Ok(None);
    };
    Ok(state.store().repo(login, rec.name())?.map(|r| (user, r)))
}
