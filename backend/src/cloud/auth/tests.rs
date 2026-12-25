use super::*;

fn setup() -> (tempfile::TempDir, Store, Auth) {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    let a = Auth::new(&s).unwrap();
    (d, s, a)
}

fn basic_header(u: &str, p: &str) -> String {
    use base64::Engine;
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{u}:{p}"))
    )
}

#[test]
fn the_header_names_the_person() {
    let (_d, s, a) = setup();
    let who = a
        .identify(&s, Some("alice"), Some("Alice A."), Some("a@x"), None)
        .unwrap();
    assert_eq!(who.login, "alice");
    assert_eq!(who.name, "Alice A.");
    assert_eq!(who.via, Via::Header);
    assert_eq!(a.person(&s, "alice"), ("Alice A.".into(), "a@x".into()));
    assert!(a.identify(&s, Some("../root"), None, None, None).is_err());
}

#[test]
fn app_passwords_open_only_their_own_login() {
    let (_d, s, a) = setup();
    let (id, pw) = a.new_app_password(&s, "alice", "Desktop").unwrap();
    assert_eq!(pw.len(), APP_PASSWORD_LEN);
    let who = a
        .identify(&s, None, None, None, Some(&basic_header("alice", &pw)))
        .unwrap();
    assert_eq!(who.via, Via::AppPassword(id));
    assert_eq!(
        a.identify(&s, None, None, None, Some(&basic_header("bob", &pw))),
        Err(Refusal::Wrong)
    );
    assert_eq!(a.identify(&s, None, None, None, None), Err(Refusal::None));
    assert!(Auth::revoke(&s, "alice", id).unwrap());
    assert_eq!(
        a.identify(&s, None, None, None, Some(&basic_header("alice", &pw))),
        Err(Refusal::Wrong)
    );
}

#[test]
fn guesses_are_throttled_and_the_right_password_still_opens() {
    let (_d, s, a) = setup();
    let (_, pw) = a.new_app_password(&s, "alice", "Desktop").unwrap();
    let ask = |p: &str| a.identify(&s, None, None, None, Some(&basic_header("alice", p)));
    for _ in 0..FAILURES {
        assert_eq!(ask("x"), Err(Refusal::Wrong));
    }
    assert_eq!(ask("x"), Err(Refusal::Throttled));
    assert!(ask(&pw).is_ok());
}

#[test]
fn a_login_flow_hands_out_its_password_once() {
    let (_d, s, a) = setup();
    let (poll, token) = Auth::start_flow(&s, "LosOS desktop (laptop)").unwrap();
    assert_eq!(Auth::poll_flow(&s, &poll).unwrap(), None);
    let flow = Auth::flow(&s, &token).unwrap().unwrap();
    assert_eq!(flow.client, "LosOS desktop (laptop)");
    let who = Who {
        login: "alice".into(),
        name: "Alice".into(),
        email: String::new(),
        via: Via::Header,
    };
    assert!(a.grant_flow(&s, &token, &who).unwrap());
    assert!(!a.grant_flow(&s, &token, &who).unwrap(), "granted once");
    let (login, pw) = Auth::poll_flow(&s, &poll).unwrap().unwrap();
    assert_eq!(login, "alice");
    assert!(a
        .identify(&s, None, None, None, Some(&basic_header("alice", &pw)))
        .is_ok());
    assert_eq!(Auth::poll_flow(&s, &poll).unwrap(), None, "only once");
    assert_eq!(
        Auth::app_passwords(&s, "alice").unwrap()[0].name,
        "LosOS desktop (laptop)"
    );
}
