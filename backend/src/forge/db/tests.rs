use super::*;

#[test]
fn token_hashes_compare_in_constant_time_shape() {
    let h = token_hash("admintoken");
    assert!(token_hash_matches(&token_hash("admintoken"), &h));
    assert!(!token_hash_matches(&token_hash("wrong"), &h));
    assert!(!token_hash_matches("short", &h));
}

#[test]
fn accounts_are_made_once_and_keep_their_case() {
    let s = Store::in_memory().unwrap();
    let a = s.ensure_user("Jana", "Jana Novak", "").unwrap();
    let b = s.ensure_user("jana", "", "jana@example.org").unwrap();
    assert_eq!(a.id, b.id);
    assert_eq!(b.login, "Jana");
    assert_eq!(
        b.full_name, "Jana Novak",
        "an empty name leaves the old one"
    );
    assert_eq!(b.email, "jana@example.org");
    assert!(s.ensure_user("settings", "", "").is_err());
}

#[test]
fn tokens_are_stored_as_hashes_and_found_by_value() {
    let s = Store::in_memory().unwrap();
    let u = s.ensure_user("notshared", "", "").unwrap();
    let (t, value) = s
        .create_token(u.id, "LosOS on laptop", &["write:repository".into()])
        .unwrap();
    assert_eq!(value.len(), 40);
    assert_eq!(t.last_eight, value[32..]);
    assert_eq!(t.scopes, vec!["write:repository".to_string()]);
    let err = s.create_token(u.id, "LosOS on laptop", &[]).unwrap_err();
    assert!(err.downcast_ref::<Exists>().is_some());
    let (who, found) = s.token_owner(&value).unwrap().unwrap();
    assert_eq!(who.login, "notshared");
    assert!(found.last_used.is_none(), "the row read before the touch");
    assert!(s.tokens(u.id).unwrap()[0].last_used.is_some());
    assert!(s.token_owner("nope").unwrap().is_none());
    let stored: String = s
        .conn()
        .query_row("SELECT hash FROM tokens", [], |r| r.get(0))
        .unwrap();
    assert_ne!(stored, value);
    assert!(s.delete_token(u.id, "LosOS on laptop").unwrap());
    assert!(!s.delete_token(u.id, "LosOS on laptop").unwrap());
    assert!(s.token_owner(&value).unwrap().is_none());
}

#[test]
fn forgejo_tokens_open_with_their_old_value() {
    let s = Store::in_memory().unwrap();
    let u = s.ensure_user("matus", "", "").unwrap();
    let value = "0123456789abcdef0123456789abcdef89abcdef";
    let salt = "Xy3kQ9mW2p";
    s.conn()
        .execute(
            "INSERT INTO tokens (user_id, name, hash, last_eight, scopes, created, salt)
             VALUES (?1, 'laptop', ?2, '89abcdef', 'write:repository', '2026-01-01T00:00:00Z', ?3)",
            params![u.id, forgejo_token_hash(value, salt), salt],
        )
        .unwrap();
    let (who, t) = s.token_owner(value).unwrap().unwrap();
    assert_eq!((who.login.as_str(), t.name.as_str()), ("matus", "laptop"));
    assert!(s
        .token_owner("ffffffffffffffffffffffffffffffff89abcdef")
        .unwrap()
        .is_none());
    assert!(s.token_owner("short").unwrap().is_none());
}

#[test]
fn repositories_are_unique_per_owner_whatever_the_case() {
    let s = Store::in_memory().unwrap();
    let u = s.ensure_user("notshared", "", "").unwrap();
    let v = s.ensure_user("jana", "", "").unwrap();
    let r = s
        .create_repo(u.id, "Losos-Config", "", Visibility::Private, "main", None)
        .unwrap();
    assert_eq!(r.owner, "notshared");
    assert!(s
        .create_repo(u.id, "losos-config", "", Visibility::Private, "main", None)
        .unwrap_err()
        .downcast_ref::<Exists>()
        .is_some());
    s.create_repo(v.id, "losos-config", "", Visibility::Public, "main", None)
        .unwrap();
    assert_eq!(
        s.repo("NOTSHARED", "losos-config").unwrap().unwrap().id,
        r.id
    );
    s.update_repo(
        r.id,
        Some("config"),
        Some("mine"),
        Some(Visibility::Internal),
        Some("trunk"),
    )
    .unwrap();
    let r = s.repo("notshared", "config").unwrap().unwrap();
    assert_eq!(
        (
            r.description.as_str(),
            r.private,
            r.visibility,
            r.default_branch.as_str()
        ),
        ("mine", true, Visibility::Internal, "trunk")
    );
    s.set_collaborator(r.id, v.id, Permission::Write).unwrap();
    assert_eq!(s.collaborator(r.id, v.id).unwrap(), Permission::Write);
    assert_eq!(s.repos_shared_with(v.id).unwrap().len(), 1);
    s.set_collaborator(r.id, v.id, Permission::None).unwrap();
    assert_eq!(s.collaborator(r.id, v.id).unwrap(), Permission::None);
    s.delete_repo(r.id).unwrap();
    assert!(s.repo("notshared", "config").unwrap().is_none());
}
