use super::*;
use crate::http::Trust;

#[test]
fn a_code_is_approved_only_once_the_box_says_so() {
    let approve = |status: u16| {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.server_addr().to_ip().unwrap());
        let box_side = std::thread::spawn(move || {
            let mut request = server.recv().unwrap();
            let mut form = String::new();
            request.as_reader().read_to_string(&mut form).unwrap();
            let shown = |name: &str| {
                let found = request.headers().iter().find(|h| h.field.as_str() == name);
                found.map_or_else(String::new, |h| h.value.to_string())
            };
            let seen = format!("{form} {} {}", shown("Cookie"), shown("Origin"));
            request.respond(tiny_http::Response::empty(status)).unwrap();
            seen
        });
        let http = Http::new(Trust::Public);
        let done = http.approve(&url, "abc", "TNZM-RDPZ").unwrap();
        let wanted = format!("user_code=TNZM-RDPZ&verdict=approve losos_session=abc {url}");
        assert_eq!(box_side.join().unwrap(), wanted);
        done
    };
    assert!(approve(200));
    assert!(!approve(303));
    assert!(!approve(403));
}

/// One request answered with `status` and `cookie`, and what it showed.
fn ask(status: u16, cookie: &str) -> (Option<String>, String) {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}", server.server_addr().to_ip().unwrap());
    let cookie = tiny_http::Header::from_bytes("Set-Cookie", cookie).unwrap();
    let box_side = std::thread::spawn(move || {
        let request = server.recv().unwrap();
        let shown = request
            .headers()
            .iter()
            .find(|h| h.field.equiv("Authorization"))
            .map(|h| h.value.to_string());
        let line = format!("{} {}", request.method(), request.url());
        let answer = tiny_http::Response::empty(status).with_header(cookie);
        request.respond(answer).unwrap();
        format!("{line} {}", shown.unwrap_or_default())
    });
    let session = Http::new(Trust::Public)
        .session(&url, "losos_at_x")
        .unwrap();
    (session, box_side.join().unwrap())
}

#[test]
fn the_boxs_cookie_comes_back_and_a_refusal_is_none() {
    let (session, asked) = ask(200, "losos_session=abc; Path=/; Secure");
    assert_eq!(session.as_deref(), Some("abc"));
    assert_eq!(asked, "POST /auth/api/oidc/session Bearer losos_at_x");
    assert_eq!(ask(200, "theme=dark").0, None);
    assert_eq!(ask(401, "losos_session=abc").0, None);
    assert_eq!(ask(404, "losos_session=abc").0, None);
}
