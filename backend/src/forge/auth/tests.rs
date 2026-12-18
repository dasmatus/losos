use super::*;

fn basic(user: &str, password: &str) -> String {
    use base64::Engine;
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"))
    )
}

#[test]
fn scopes_are_families_and_write_implies_read() {
    let s = |v: &[&str]| {
        v.iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
    };
    assert!(scopes_allow(&s(&["write:repository"]), "repository", false));
    assert!(scopes_allow(&s(&["write:repository"]), "repository", true));
    assert!(!scopes_allow(&s(&["read:repository"]), "repository", true));
    assert!(!scopes_allow(&s(&["read:user"]), "repository", false));
    assert!(scopes_allow(&s(&["all"]), "admin", true));
    assert!(validate_scopes(&s(&["write:repository", "read:user"])).is_ok());
    assert!(validate_scopes(&s(&[])).is_err());
    assert!(validate_scopes(&s(&["write:everything"])).is_err());
    assert!(validate_scopes(&s(&["sudo"])).is_err());
}

#[test]
fn headers_parse_both_ways_git_and_tools_send_them() {
    assert_eq!(
        parse_authorization(&basic("notshared", "abc")),
        Some(Credential::Basic {
            user: "notshared".into(),
            password: "abc".into()
        })
    );
    assert_eq!(
        parse_authorization("token abc"),
        Some(Credential::Token("abc".into()))
    );
    assert_eq!(
        parse_authorization("Bearer abc"),
        Some(Credential::Token("abc".into()))
    );
    assert_eq!(parse_authorization("Digest x"), None);
    assert_eq!(parse_authorization("Basic !!!"), None);
}

#[test]
fn callers_resolve_by_token_header_or_nothing() {
    let store = Store::in_memory().unwrap();
    let admin = super::super::db::token_hash("admintoken");
    let u = store.ensure_user("notshared", "", "").unwrap();
    let (_, value) = store
        .create_token(u.id, "laptop", &["read:repository".into()])
        .unwrap();

    let c = resolve(
        &store,
        &admin,
        false,
        None,
        Some(&basic("notshared", &value)),
        None,
    )
    .unwrap()
    .unwrap();
    assert_eq!(c.user().unwrap().login, "notshared");
    assert!(c.allows("repository", false) && !c.allows("repository", true));

    let c = resolve(
        &store,
        &admin,
        false,
        None,
        Some(&basic(&value, "x-oauth-basic")),
        None,
    )
    .unwrap()
    .unwrap();
    assert_eq!(c.user().unwrap().login, "notshared");

    assert_eq!(
        resolve(
            &store,
            &admin,
            false,
            None,
            Some(&basic("notshared", "wrong")),
            None
        )
        .unwrap(),
        Err(Refused::BadCredentials)
    );

    let c = resolve(&store, &admin, false, None, Some("token admintoken"), None)
        .unwrap()
        .unwrap();
    assert!(c.is_site_admin());
    let c = resolve(
        &store,
        &admin,
        false,
        None,
        Some("token admintoken"),
        Some("notshared"),
    )
    .unwrap()
    .unwrap();
    assert_eq!(c.user().unwrap().login, "notshared");

    // The header counts only where nginx is the one who sent it.
    let header = Some(("jana", "Jana Novak", "jana@example.org"));
    assert_eq!(
        resolve(&store, &admin, false, header, None, None)
            .unwrap()
            .unwrap(),
        Caller::nobody()
    );
    let c = resolve(&store, &admin, true, header, None, None)
        .unwrap()
        .unwrap();
    assert_eq!(c.user().unwrap().full_name, "Jana Novak");
    assert!(
        store.user("jana").unwrap().is_some(),
        "the first sign-in makes the account"
    );
    assert_eq!(
        resolve(&store, &admin, true, None, None, None)
            .unwrap()
            .unwrap(),
        Caller::nobody()
    );
}

#[test]
fn permission_follows_ownership_collaboration_and_visibility() {
    let store = Store::in_memory().unwrap();
    let owner = store.ensure_user("notshared", "", "").unwrap();
    let jana = store.ensure_user("jana", "", "").unwrap();
    let repo = store
        .create_repo(owner.id, "r", "", Visibility::Private, "main", None)
        .unwrap();
    let p = |c: &Caller| c.permission(&store, &repo).unwrap();
    assert_eq!(p(&Caller::person(owner.clone())), Permission::Admin);
    assert_eq!(p(&Caller::person(jana.clone())), Permission::None);
    assert_eq!(p(&Caller::nobody()), Permission::None);
    store
        .set_collaborator(repo.id, jana.id, Permission::Write)
        .unwrap();
    assert_eq!(p(&Caller::person(jana.clone())), Permission::Write);
    let public = store
        .create_repo(owner.id, "p", "", Visibility::Public, "main", None)
        .unwrap();
    assert_eq!(
        Caller::nobody().permission(&store, &public).unwrap(),
        Permission::Read
    );
    // A read-only token cannot push even to the caller's own repository.
    let (t, _) = store
        .create_token(owner.id, "t", &["read:repository".into()])
        .unwrap();
    let c = Caller::with_token(owner.clone(), &t);
    assert_eq!(c.repo_access(&store, &repo).unwrap(), Permission::Read);
    let (t, _) = store
        .create_token(jana.id, "u", &["read:user".into()])
        .unwrap();
    let c = Caller::with_token(jana.clone(), &t);
    assert_eq!(c.repo_access(&store, &public).unwrap(), Permission::None);
    // Internal: every account on the box reads it, nobody else does.
    let ours = store
        .create_repo(owner.id, "i", "", Visibility::Internal, "main", None)
        .unwrap();
    let eva = store.ensure_user("eva", "", "").unwrap();
    assert_eq!(
        Caller::person(eva).permission(&store, &ours).unwrap(),
        Permission::Read
    );
    assert_eq!(
        Caller::nobody().permission(&store, &ours).unwrap(),
        Permission::None
    );
    store
        .set_collaborator(ours.id, jana.id, Permission::Write)
        .unwrap();
    assert_eq!(
        Caller::person(jana).permission(&store, &ours).unwrap(),
        Permission::Write
    );
}
