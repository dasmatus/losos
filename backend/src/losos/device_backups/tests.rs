//! `only`: the terminal client's `losos cloud setup` and `losos repos setup`
//! ask for one credential, and the other app is not asked at all.

use super::Backups;
use crate::fake::FakeLosos;
use crate::people::{Person, OWNER};

fn owner() -> Person {
    Person::build()
        .name("matus".to_string())
        .display_name(String::new())
        .groups(vec![OWNER.to_string()])
        .done()
}

fn both_up() -> FakeLosos {
    let mut appliance = FakeLosos::new().with_config_repo();
    appliance.state_mut().set_claimed(true);
    appliance.cloud_answers_mut().push_back((
        200,
        br#"{"ocs":{"meta":{"status":"ok"},"data":{"apppassword":"AbCd-EfGh-1234"}}}"#.to_vec(),
    ));
    appliance.git_routes_mut().insert(
        "adminTokenCreate notshared".to_string(),
        (
            201,
            r#"{"id":3,"name":"LosOS on laptop","token":"9f8e7d6c5b4a"}"#.to_string(),
        ),
    );
    appliance
}

#[test]
fn only_the_cloud_leaves_losos_repos_alone() {
    let mut appliance = both_up();
    let person = owner();
    let out = Backups::mint(&mut appliance, &person, "laptop", Some("cloud")).unwrap();
    assert_eq!(out["cloud"]["appPassword"], "AbCd-EfGh-1234");
    assert!(out["repos"].is_null());
    assert!(out.get("reposOff").is_none(), "{out}");
    assert!(
        appliance.git_calls().is_empty(),
        "{:?}",
        appliance.git_calls()
    );
}

#[test]
fn only_repos_leaves_losos_cloud_alone() {
    let mut appliance = both_up();
    let person = owner();
    let out = Backups::mint(&mut appliance, &person, "laptop", Some("repos")).unwrap();
    assert_eq!(out["repos"]["token"], "9f8e7d6c5b4a");
    assert!(out["cloud"].is_null());
    assert!(
        appliance.cloud_calls().is_empty(),
        "{:?}",
        appliance.cloud_calls()
    );
}

#[test]
fn only_repos_on_a_box_without_losos_repos_says_so() {
    let mut appliance = FakeLosos::new();
    appliance.state_mut().set_claimed(true);
    let person = owner();
    let out = Backups::mint(&mut appliance, &person, "laptop", Some("repos")).unwrap();
    assert_eq!(out["reposOff"], true);
    assert!(
        appliance.cloud_calls().is_empty(),
        "{:?}",
        appliance.cloud_calls()
    );
}

/// The extractor's answer for one body: the device and `only`, or the refusal.
async fn read(body: &'static str) -> (u16, String) {
    use super::ask::Ask;
    use actix_web::{test as call, web, App};
    let echo = |ask: web::Json<Ask>| async move { format!("{} {:?}", ask.device(), ask.only()) };
    let app = call::init_service(
        App::new().service(
            web::resource("/")
                .app_data(Ask::config())
                .route(web::post().to(echo)),
        ),
    )
    .await;
    let req = call::TestRequest::post()
        .uri("/")
        .insert_header(("content-type", "application/json"))
        .set_payload(body)
        .to_request();
    let answer = call::call_service(&app, req).await;
    let status = answer.status().as_u16();
    (
        status,
        String::from_utf8(call::read_body(answer).await.to_vec()).unwrap(),
    )
}

#[actix_web::test]
async fn the_body_is_read_strictly() {
    let shape = serde_json::json!({ "error": super::ask::Ask::shape() }).to_string();
    let repos = read(r#"{"device":"laptop","only":"repos"}"#).await;
    assert_eq!(repos, (200, "laptop Some(\"repos\")".to_owned()));
    assert_eq!(
        read(r#"{"device":"laptop"}"#).await,
        (200, "laptop None".to_owned())
    );
    assert_eq!(
        read(r#"{"device":"laptop","only":"mail"}"#).await,
        (400, shape.clone())
    );
    assert_eq!(read("[]").await, (400, shape));
}
