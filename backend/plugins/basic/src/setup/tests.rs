//! The first run, walked form by form on a box made of fixtures.

mod bench;

use crate::host::Answer;
use bench::{Bench, Browser};
use serde_json::json;

#[test]
fn https_walks_from_the_password_to_the_desktop() {
    let mut fake = Bench::fresh();
    fake.login_after = 2;
    let mut browser = Browser::on("https");
    let first = browser.get(&mut fake, "/basic/setup");
    assert!(first.contains("data-step=\"password\"") && first.contains("name=\"username\""));
    assert!(!first.contains("<script") && !first.contains("style="));
    assert!(first.contains("/assets/setup-CD.css"));
    let to = browser.sent(&mut fake, "POST", "/basic/setup", Bench::form());
    assert_eq!(to, "/basic/setup?step=key");
    let claim = fake
        .asked
        .iter()
        .find(|ask| ask.0 == "POST /api/setup/claim");
    let body = json!({"name": "matus", "password": "Correct-Horse-9"});
    assert_eq!(
        claim.map(|ask| (&ask.1, &ask.2)),
        Some((&None, &Some(body)))
    );
    // No cookie holds the password, and the session is LosOS Login's.
    assert!(browser
        .cookies
        .iter()
        .all(|(_, value)| !value.contains("Horse")));
    assert_eq!(browser.cookie("losos_session"), Some("s1"));
    let key = browser.get(&mut fake, "/basic/setup?step=key");
    assert!(key.contains(&Bench::key()) && key.contains("wizard-print-sheet"));
    assert!(
        key.contains("wizard-cells"),
        "a new step comes with the wipe"
    );
    let again = browser.get(&mut fake, "/basic/setup?step=key");
    assert!(!again.contains("wizard-cells"), "a reload does not");
    // Every other page waits for the end of setup.
    assert_eq!(
        browser.sent(&mut fake, "GET", "/basic/", ""),
        "/basic/setup"
    );
    browser.get(&mut fake, "/basic/setup?step=passkey");
    assert_eq!(
        browser.sent(&mut fake, "GET", "/basic/setup?step=finish", ""),
        "/basic/"
    );
    assert_eq!(
        browser.cookie("losos_spare"),
        None,
        "signed in as the person"
    );
    let desk = browser.get(&mut fake, "/basic/");
    assert!(desk.contains("data-stage=\"preview\"") && desk.contains(" inert"));
    assert!(desk.contains("wizard-dock") && desk.contains("desktop-ready"));
    assert_eq!(
        browser.sent(&mut fake, "POST", "/basic/setup", "do=home"),
        "/basic/"
    );
    assert_eq!(browser.cookie("losos_basic_setup"), None);
    let home = browser.get(&mut fake, "/basic/");
    assert!(home.contains("data-stage=\"home\"") && !home.contains("wizard-dock"));
    assert!(!browser.get(&mut fake, "/basic/").contains("data-stage"));
}

#[test]
fn plain_http_starts_with_the_certificate_and_ends_with_the_spare_key() {
    let mut fake = Bench::fresh();
    let mut browser = Browser::on("http");
    let trust = browser.get(&mut fake, "/basic/setup");
    assert!(trust.contains("data-step=\"trust\""));
    assert!(trust.contains("href=\"/setup/losos.crt\"") && trust.contains("wizard.trust.match"));
    assert!(!trust.contains("AA:BB"), "only the box's screen shows it");
    assert!(trust.contains("https://losos.local/basic/setup"));
    browser.get(&mut fake, "/basic/setup?step=password");
    let resp = browser.send(&mut fake, "POST", "/basic/setup", Bench::form());
    assert_eq!(resp.status, 303);
    let secure =
        |(name, value): &(String, String)| name == "set-cookie" && value.contains("Secure");
    assert!(
        !resp.headers.iter().any(secure),
        "http drops a Secure cookie"
    );
    assert_eq!(browser.cookie("losos_session"), None);
    assert!(fake.logins.is_empty(), "LosOS Login is on https only");
    assert_eq!(
        browser.sent(&mut fake, "GET", "/basic/setup?step=finish", ""),
        "/basic/"
    );
    let desk = browser.get(&mut fake, "/basic/");
    assert!(desk.contains("desktop-spare-key"));
    assert!(desk.contains("wizard.desktop.spare.plainHttp"));
    assert_eq!(browser.cookie("losos_spare"), Some(Bench::key().as_str()));
}

#[test]
fn a_form_with_a_fault_comes_back_with_the_name_and_no_password() {
    let mut fake = Bench::fresh();
    let mut browser = Browser::on("https");
    let form = Bench::form().replace("confirm-password=C", "confirm-password=X");
    let resp = browser.send(&mut fake, "POST", "/basic/setup", &form);
    let page = String::from_utf8(resp.body).expect("text");
    assert_eq!(resp.status, 400);
    assert!(page.contains("wizard.signin.mismatch") && page.contains("value=\"matus\""));
    assert!(!page.contains("Horse"));
    let bad = Bench::form().replace("Matus", "9lives");
    let resp = browser.send(&mut fake, "POST", "/basic/setup", &bad);
    assert!(String::from_utf8_lossy(&resp.body).contains("wizard.signin.badName"));
    assert!(fake
        .asked
        .iter()
        .all(|ask| ask.0 != "POST /api/setup/claim"));
}

#[test]
fn a_box_not_ready_is_waited_for() {
    let mut fake = Bench::fresh();
    let mut browser = Browser::on("https");
    let not_yet = json!({"claimed": false, "ready": false, "waitingFor": "LosOS Cloud"});
    Bench::put(&mut fake, "GET /api/setup/claim", not_yet);
    let page = browser.get(&mut fake, "/basic/setup");
    assert!(page.contains("http-equiv=\"refresh\"") && page.contains("LosOS Cloud"));
    assert!(page.contains(" disabled"));
    let ready = json!({"claimed": false, "ready": true});
    Bench::put(&mut fake, "GET /api/setup/claim", ready);
    let page = browser.get(&mut fake, "/basic/setup");
    assert!(page.contains("wizard.signin.readyTitle") && !page.contains("http-equiv=\"refresh\""));
}

#[test]
fn a_slow_login_is_asked_again_on_the_last_step() {
    let mut fake = Bench::fresh();
    fake.login_after = 50;
    let mut browser = Browser::on("https");
    browser.send(&mut fake, "POST", "/basic/setup", Bench::form());
    let wait = browser.get(&mut fake, "/basic/setup?step=finish");
    assert!(wait.contains("setup-starting") && wait.contains("http-equiv=\"refresh\""));
    fake.login_after = 0;
    let ask = browser.get(&mut fake, "/basic/setup?step=finish");
    assert!(ask.contains("name=\"password\"") && ask.contains("value=\"matus\""));
    let form = "do=sign-in&username=matus&password=Correct-Horse-9";
    let to = browser.sent(&mut fake, "POST", "/basic/setup", form);
    assert_eq!(to, "/basic/setup?step=finish&tried=1");
    assert_eq!(browser.sent(&mut fake, "GET", &to, ""), "/basic/");
    // An address LosOS Login has no cookie for: the spare key stays.
    browser.cookies.retain(|(name, _)| name != "losos_session");
    let mut lost = Browser::on("https");
    lost.cookies = vec![
        ("losos_spare".into(), Bench::key()),
        (
            "losos_basic_setup".into(),
            "finish:notshared:matus::".into(),
        ),
    ];
    lost.sent(&mut fake, "GET", &to, "");
    assert_eq!(
        lost.cookie("losos_basic_setup"),
        Some("finish:notshared:matus:address:")
    );
}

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
fn an_unclaimed_box_sends_the_sign_in_page_to_setup() {
    let mut fake = Bench::fresh();
    fake.login_after = 9;
    let sent = Browser::on("https").sent(&mut fake, "GET", "/basic/sign-in", "");
    assert_eq!(sent, "/basic/setup");
}

#[test]
fn a_refused_claim_says_why() {
    let mut fake = Bench::fresh();
    let taken = Answer {
        status: 409,
        json: json!({"error": "This box has an owner."}),
    };
    fake.direct.insert("POST /api/setup/claim".into(), taken);
    let resp = Browser::on("https").send(&mut fake, "POST", "/basic/setup", Bench::form());
    let page = String::from_utf8_lossy(&resp.body);
    assert_eq!(resp.status, 409);
    assert!(page.contains("wizard.signin.notSet") && page.contains("This box has an owner."));
}
