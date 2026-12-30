//! Set up over plain http, then signed in on the encrypted page.

use super::bench::{Bench, Browser};

#[test]
fn the_last_step_goes_on_over_https_and_signs_the_person_in() {
    let mut fake = Bench::fresh();
    let mut plain = Browser::on("http");
    plain.send(&mut fake, "POST", "/basic/setup", Bench::form());
    plain.sent(&mut fake, "GET", "/basic/setup?step=finish", "");
    assert_eq!(
        plain.cookie("losos_basic_setup"),
        Some("finish:notshared:matus:plainHttp:")
    );
    let mut over = Browser::on("https");
    over.set_cookies(plain.cookies().clone());
    let ask = over.get(&mut fake, "/basic/setup?step=finish");
    assert!(ask.contains("name=\"password\"") && ask.contains("value=\"matus\""));
    let form = "do=sign-in&username=matus&password=Correct-Horse-9";
    let to = over.sent(&mut fake, "POST", "/basic/setup", form);
    assert_eq!(over.sent(&mut fake, "GET", &to, ""), "/basic/");
    assert!(over.get(&mut fake, "/basic/").contains("desktop-ready"));
    assert_eq!(over.cookie("losos_spare"), None, "signed in as the person");
}
