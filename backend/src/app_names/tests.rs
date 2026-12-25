use super::*;

fn listed(name: &str, display: &str, groups: &[&str]) -> crate::people::Listed {
    crate::people::Listed::build()
        .name(name.into())
        .display_name(display.into())
        .email(format!("{name}@example.org"))
        .groups(groups.iter().map(ToString::to_string).collect())
        .disabled(false)
        .done()
}

#[test]
fn the_owner_is_their_own_account_and_a_blank_name_is_the_sign_in_name() {
    let owner = profile(&listed(
        "matus",
        "Matus K",
        &["losos-admins", "losos-owner"],
    ));
    assert_eq!(owner.account, "notshared");
    assert_eq!(owner.name, "Matus K");
    let eva = profile(&listed("eva", "  ", &["losos-backup"]));
    assert_eq!((eva.account.as_str(), eva.name.as_str()), ("eva", "eva"));
    assert_eq!(eva.email, "eva@example.org");
}

#[test]
fn the_name_goes_to_losos_repos() {
    let mut l = crate::fake::FakeLosos::new();
    l.git_routes_mut()
        .insert("adminAccountEnsure eva".into(), (200, "{}".into()));
    let who = profile(&listed("eva", "--help", &[]));
    assert!(sync(&mut l, &who));
    assert!(l.git_calls().iter().any(|k| k == "adminAccountEnsure eva"));
}

#[test]
fn an_account_is_made_with_the_name_and_a_down_app_is_retried() {
    let mut l = crate::fake::FakeLosos::new();
    l.git_routes_mut()
        .insert("adminAccountEnsure eva".into(), (200, "{}".into()));
    let who = profile(&listed("eva", "Eva", &[]));
    assert_eq!(git(&mut l, &who).unwrap(), Outcome::Set);
    assert!(sync(&mut l, &who));
    // The fake LosOS Repos answers nothing else: not up, so asked again.
    let oma = profile(&listed("oma", "Oma", &[]));
    assert!(!sync(&mut l, &oma));
}

#[test]
fn git_gets_the_name_and_keeps_an_address_it_was_not_given() {
    let op = |email: &str| crate::config_repo::GitOp::EnsureUser {
        login: "eva".into(),
        full_name: "Eva N".into(),
        email: email.into(),
        admin: None,
    };
    let body = op("eva@example.org").variables()["input"].clone();
    assert_eq!(body["full_name"], "Eva N");
    assert_eq!(body["email"], "eva@example.org");
    // An empty address is sent empty, and LosOS Repos keeps what it had.
    let body = op("").variables()["input"].clone();
    assert_eq!(body["email"], "");
}
