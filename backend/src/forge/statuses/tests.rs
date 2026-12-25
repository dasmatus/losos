use super::*;

#[test]
fn a_new_state_replaces_the_old_one() {
    let store = Store::in_memory().unwrap();
    let user = store.ensure_user("matus", "Matus", "").unwrap();
    let repo = store
        .create_repo(
            user.id(),
            "site",
            "",
            crate::forge::db::Visibility::Private,
            "main",
            None,
        )
        .unwrap();
    let sha = "A".repeat(40);
    let mut s = NewStatus::build()
        .state(State::Pending)
        .context("CI / build (push)".into())
        .description("Waiting for a box".into())
        .target_url("/ci/runs/1".into())
        .done();
    assert!(s.fault().is_none());
    set(&store, repo.id(), &sha, &s, "losos-ci").unwrap();
    s.set_state(State::Success);
    set(&store, repo.id(), &sha, &s, "losos-ci").unwrap();
    let all = list(&store, repo.id(), &sha.to_lowercase()).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(*all[0].state(), State::Success);
    assert_eq!(Status::combined(&all), "success");
}
