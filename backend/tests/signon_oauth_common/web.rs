//! What the two HTTP suites share: requests as nginx forwards them from
//! the box's name, and an app with every LosOS Login route.

use actix_web::dev::ServiceResponse;
use actix_web::test::TestRequest;
use losos_ctl::signon::token::Token;

pub(crate) fn from_box(req: TestRequest) -> TestRequest {
    req.insert_header(("host", "box.local"))
        .insert_header(("x-forwarded-for", "192.0.2.7"))
}

pub(crate) fn form(path: &str, pairs: &[(&str, &str)]) -> TestRequest {
    from_box(TestRequest::post().uri(path)).set_form(pairs)
}

pub(crate) fn cookie(token: &Token) -> String {
    format!("losos_session={}", token.expose())
}

pub(crate) fn header(r: &ServiceResponse, name: &str) -> String {
    r.headers()
        .get(name)
        .map_or_default(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
}

macro_rules! app {
    ($fixture:expr) => {
        actix_web::test::init_service(
            actix_web::App::new()
                .configure(|c| {
                    losos_ctl::signon::http::Route::register(c, $fixture.service().clone())
                })
                .configure(|c| losos_ctl::signon::page::SignInPage::register(c, Default::default()))
                .configure(|c| {
                    losos_ctl::signon::oauth::http::OauthRoute::register(
                        c,
                        $fixture.oauth().clone(),
                    )
                }),
        )
        .await
    };
}

pub(crate) fn device_grant() -> &'static str {
    "urn:ietf:params:oauth:grant-type:device_code"
}
