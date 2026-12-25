use super::*;
use actix_web::middleware::from_fn;
use actix_web::test::{call_service, init_service, TestRequest};
use actix_web::{web, App};

#[actix_web::test]
async fn git_is_challenged_and_a_page_is_not() {
    let refuse = || async { Err::<HttpResponse, Fail>(Fail::unauthorized("Sign in.")) };
    let app = App::new()
        .route("/", web::get().to(refuse))
        .wrap(from_fn(Challenge::for_programs));
    let app = init_service(app).await;
    let git = call_service(&app, TestRequest::get().uri("/").to_request()).await;
    assert_eq!(git.status(), StatusCode::UNAUTHORIZED);
    assert!(git.headers().contains_key(header::WWW_AUTHENTICATE));
    let page = TestRequest::get()
        .uri("/")
        .insert_header(("sec-fetch-mode", "cors"));
    let page = call_service(&app, page.to_request()).await;
    assert_eq!(page.status(), StatusCode::UNAUTHORIZED);
    assert!(!page.headers().contains_key(header::WWW_AUTHENTICATE));
}
