//! A Matrix token is judged as the homeserver would read it.

use super::*;

#[test]
fn an_encoded_page_token_is_judged_as_the_page_token_it_is() {
    let r = rig();
    add(&r.people, "eva");
    let eva = person("eva", "Eva", &[]);
    r.chat
        .sso_ticket(&r.people, &eva, "http://element.test/")
        .unwrap();
    let page = r
        .chat
        .session(&person("eva", "Eva", &[]), None, None)
        .unwrap();
    let mut none = asked();
    none.set_cookie(None);
    let encoded: String = page
        .access_token()
        .bytes()
        .fold(String::new(), |mut out, b| {
            let _ = std::fmt::Write::write_fmt(&mut out, format_args!("%{b:02X}"));
            out
        });
    none.set_original_url(format!(
        "https://mattbox.local/_matrix/client/v3/sync?access_token={encoded}"
    ));
    let presented = Presented::of(None, none.original_url());
    assert_eq!(presented.token(), Some(page.access_token().as_str()));
    let verdict = r
        .chat
        .authorize(&r.people, &none, presented.token(), &|_| false)
        .unwrap();
    assert_eq!(verdict, Verdict::SignIn);
}
