use super::*;

/// One edge with the boxes `home` and `office`, all of them live.
struct Edge {
    sign_in: SignIn,
    live: BTreeSet<String>,
}

impl Edge {
    fn new() -> Self {
        let edge = Self {
            sign_in: SignIn::default(),
            live: ["home", "office"].map(String::from).into(),
        };
        edge.says("home", &["anna", "peter"], 10);
        edge.says("office", &["anna", "jana"], 10);
        edge
    }

    fn says(&self, id: &str, names: &[&str], load: u32) {
        let token = format!("{id}-token");
        let people = names.iter().map(|name| Digest::account(&token, name));
        let report = Report::build()
            .lan(id.to_string())
            .people(people.collect())
            .done();
        self.sign_in.note(id, &token, Some(&report), Some(load));
    }

    fn sends(&self, name: &str) -> String {
        let place = self.sign_in.find(&self.live, name).expect("a box");
        place.lan().clone()
    }
}

#[test]
fn a_name_leads_to_the_box_that_has_it() {
    let edge = Edge::new();
    assert_eq!(edge.sends("peter"), "home");
    assert_eq!(edge.sends(" Jana "), "office");
}

#[test]
fn a_name_on_two_boxes_keeps_its_box_until_that_box_is_busy() {
    let edge = Edge::new();
    let first = edge.sends("anna");
    assert_eq!(edge.sends("anna"), first);
    edge.says(&first, &["anna"], 400);
    let second = edge.sends("anna");
    assert_ne!(second, first);
    edge.says(&second, &["anna"], 900);
    assert_eq!(edge.sends("anna"), first, "both busy: the less busy one");
}

#[test]
fn a_busy_box_is_not_left_for_one_without_the_account() {
    let edge = Edge::new();
    edge.says("home", &["peter"], 900);
    assert_eq!(edge.sends("peter"), "home");
}

#[test]
fn a_name_nobody_has_gets_a_box_like_any_other() {
    let edge = Edge::new();
    let place = edge.sends("nobody");
    assert_eq!(edge.sends("nobody"), place);
}

#[test]
fn a_box_can_be_named() {
    let edge = Edge::new();
    assert_eq!(edge.sends("anna@home"), "home");
    assert_eq!(edge.sends("anna@Office"), "office");
}

#[test]
fn a_box_that_is_gone_gets_nobody() {
    let mut edge = Edge::new();
    edge.live.remove("home");
    assert_eq!(edge.sends("peter"), "office");
    assert_eq!(edge.sign_in.names(&edge.live), ["office".into()].into());
    edge.live.clear();
    assert_eq!(edge.sign_in.find(&edge.live, "peter"), None);
}

#[test]
fn only_the_listed_boxes_take_part() {
    let mut edge = Edge::new();
    edge.sign_in = SignIn::new(SignInOpts::new("office, spare"));
    edge.says("home", &["peter"], 0);
    edge.says("office", &["anna"], 0);
    assert_eq!(edge.sends("peter"), "office");
    assert!(!edge.sign_in.takes("home"));
}

#[test]
fn a_box_that_says_nothing_or_nonsense_is_forgotten() {
    let edge = Edge::new();
    edge.sign_in.note("home", "home-token", None, None);
    let nonsense = Report::build()
        .lan("evil.example/".into())
        .people(vec![])
        .done();
    edge.sign_in
        .note("office", "office-token", Some(&nonsense), None);
    assert_eq!(edge.sign_in.names(&edge.live), BTreeSet::new());
}

#[test]
fn a_box_reports_its_enabled_accounts_and_no_name() {
    let file = r#"{"users":{"anna":{"disabled":false,"password":"x"},"old":{"disabled":true}}}"#;
    let report = People::read(file, "Home", "secret").expect("a report");
    assert_eq!(report.lan(), "home");
    assert_eq!(report.people(), &[Digest::account("secret", "anna")]);
    let sent = serde_json::to_string(&report).expect("JSON");
    assert!(!sent.contains("anna"));
    assert_ne!(
        Digest::account("secret", "anna"),
        Digest::account("other", "anna")
    );
}

#[tokio::test]
async fn an_edge_that_never_asked_hears_of_no_account() {
    let people = People::default();
    let file = std::env::temp_dir().join(format!("losos-people-{}", std::process::id()));
    std::fs::write(&file, r#"{"users":{"anna":{}}}"#).expect("write");
    let path = file.to_str();
    assert_eq!(people.report(path, Some("home"), "t").await, None);
    people.heard(Some(r#"{"signIn":true}"#));
    assert!(people.report(path, Some("home"), "t").await.is_some());
    people.heard(None);
    assert_eq!(people.report(path, Some("home"), "t").await, None);
    std::fs::remove_file(&file).expect("remove");
}
