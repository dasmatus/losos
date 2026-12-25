//! Who may set a box up, and what stays on https.

use super::bench::{Bench, Browser};
use crate::host::Answer;
use alloc::vec;
use serde_json::{json, Value};

#[test]
fn a_claimed_box_is_not_set_up_twice() {
    let mut fake = Bench::fresh();
    Bench::put(&mut fake, "GET /api/setup/claim", json!({"claimed": true}));
    let next = "/basic/setup?next=/basic/storage";
    let https = Browser::on("https").sent(&mut fake, "GET", next, "");
    assert_eq!(https, "/basic/storage");
    let http = Browser::on("http").sent(&mut fake, "GET", next, "");
    assert_eq!(http, "https://losos.local/basic/storage");
    let safe = Browser::on("https").sent(&mut fake, "GET", "/basic/setup?next=//x.example", "");
    assert_eq!(safe, "/basic/");
}

#[test]
fn a_page_on_another_name_cannot_call_itself_the_box() {
    let mut fake = Bench::fresh();
    let mut browser = Browser::on("http");
    let claimed_at =
        |fake: &crate::tests::fake::Fake| fake.from().as_ref().map(|from| from.host().clone());
    // The address nginx saw stands: lososd refuses the claim by it.
    browser.set_named("192.168.1.5");
    browser.send(&mut fake, "POST", "/basic/setup", Bench::form());
    assert_eq!(claimed_at(&fake).as_deref(), Some("losos.local"));
    browser.set_named("losos.local:8080");
    browser.cookies_mut().clear();
    browser.send(&mut fake, "POST", "/basic/setup", Bench::form());
    assert_eq!(claimed_at(&fake).as_deref(), Some("losos.local:8080"));
}

#[test]
fn plain_http_never_signs_in_to_losos_login() {
    let mut fake = Bench::fresh();
    let mut browser = Browser::on("http");
    browser.set_cookies(vec![(
        "losos_basic_setup".into(),
        "finish:notshared:matus::".into(),
    )]);
    let form = "do=sign-in&username=matus&password=Correct-Horse-9";
    let to = browser.sent(&mut fake, "POST", "/basic/setup", form);
    assert_eq!(to, "/basic/setup");
    assert!(fake.logins().is_empty(), "LosOS Login is on https only");
    assert_eq!(browser.cookie("losos_session"), None);
}

#[test]
fn back_from_the_desktop_offers_no_password_it_cannot_set() {
    let mut fake = Bench::fresh();
    let mut browser = Browser::on("https");
    browser.send(&mut fake, "POST", "/basic/setup", Bench::form());
    let keyed = browser.get(&mut fake, "/basic/setup?step=password");
    assert!(keyed.contains("set-password") && keyed.contains("new-password"));
    browser.sent(&mut fake, "GET", "/basic/setup?step=finish", "");
    assert_eq!(browser.cookie("losos_spare"), None);
    let set = browser.get(&mut fake, "/basic/setup?step=password");
    assert!(set.contains("wizard.signin.done.title"));
    assert!(!set.contains("set-password") && !set.contains("new-password"));
}

#[test]
fn a_claim_without_an_answer_can_be_sent_again() {
    let mut fake = Bench::fresh();
    let claim = "POST /api/setup/claim";
    let answer = fake.direct().get(claim).cloned().expect("a claim");
    let silent = Answer::new(502, Value::Null);
    fake.direct_mut().insert(claim.into(), silent);
    let mut browser = Browser::on("https");
    let resp = browser.send(&mut fake, "POST", "/basic/setup", Bench::form());
    assert_eq!(resp.status, 502);
    // The box went on alone and has an owner, whose key nobody has seen.
    Bench::put(&mut fake, "GET /api/setup/claim", json!({"claimed": true}));
    let page = browser.get(&mut fake, "/basic/setup");
    assert!(page.contains("wizard.signin.err.lost") && page.contains("new-password"));
    let other = Browser::on("https").sent(&mut fake, "GET", "/basic/setup", "");
    assert_eq!(other, "/basic/", "only the browser that sent it");
    fake.direct_mut().insert(claim.into(), answer);
    let to = browser.sent(&mut fake, "POST", "/basic/setup", Bench::form());
    assert_eq!(to, "/basic/setup?step=key");
    assert_eq!(browser.cookie("losos_spare"), Some(Bench::key().as_str()));
}

#[test]
fn a_box_someone_else_took_lets_go_of_a_lost_claim() {
    let mut fake = Bench::fresh();
    Bench::put(&mut fake, "GET /api/setup/claim", json!({"claimed": true}));
    let taken = Answer::new(409, json!({"error": "This box has an owner."}));
    fake.direct_mut()
        .insert("POST /api/setup/claim".into(), taken);
    let mut browser = Browser::on("https");
    browser.set_cookies(vec![(
        "losos_basic_setup".into(),
        "password:::::lost".into(),
    )]);
    let resp = browser.send(&mut fake, "POST", "/basic/setup", Bench::form());
    assert_eq!(resp.status, 409);
    let to = browser.sent(&mut fake, "GET", "/basic/setup", "");
    assert_eq!(to, "/basic/");
}
