//! Who may set a box up, and what stays on https.

use super::bench::{Bench, Browser};
use serde_json::json;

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
    let claimed_at = |fake: &crate::tests::fake::Fake| fake.from.clone().map(|from| from.host);
    // The address nginx saw stands: lososd refuses the claim by it.
    browser.named = "192.168.1.5";
    browser.send(&mut fake, "POST", "/basic/setup", Bench::form());
    assert_eq!(claimed_at(&fake).as_deref(), Some("losos.local"));
    browser.named = "losos.local:8080";
    browser.cookies.clear();
    browser.send(&mut fake, "POST", "/basic/setup", Bench::form());
    assert_eq!(claimed_at(&fake).as_deref(), Some("losos.local:8080"));
}

#[test]
fn plain_http_never_signs_in_to_losos_login() {
    let mut fake = Bench::fresh();
    let mut browser = Browser::on("http");
    browser.cookies = vec![(
        "losos_basic_setup".into(),
        "finish:notshared:matus::".into(),
    )];
    let form = "do=sign-in&username=matus&password=Correct-Horse-9";
    let to = browser.sent(&mut fake, "POST", "/basic/setup", form);
    assert_eq!(to, "/basic/setup");
    assert!(fake.logins.is_empty(), "LosOS Login is on https only");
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
