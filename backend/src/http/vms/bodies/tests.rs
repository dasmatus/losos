use super::{Bodies, NewOrder};
use crate::market::Op;
use actix_web::{test as call, web, App};

/// The answer to one order: its first-boot script, or the refusal.
async fn order(body: String) -> (u16, String) {
    let echo = |order: web::Json<NewOrder>| async move {
        match Op::from(order.into_inner()) {
            Op::VmOrder { user_data, .. } => format!("{user_data:?}"),
            other => format!("{other:?}"),
        }
    };
    let app = call::init_service(
        App::new().service(
            web::resource("/api/vms/orders")
                .app_data(Bodies::config())
                .route(web::post().to(echo)),
        ),
    )
    .await;
    let req = call::TestRequest::post()
        .uri("/api/vms/orders")
        .insert_header(("content-type", "application/json"))
        .set_payload(body)
        .to_request();
    let answer = call::call_service(&app, req).await;
    let status = answer.status().as_u16();
    let text = call::read_body(answer).await.to_vec();
    (status, String::from_utf8(text).unwrap())
}

fn with_script(script: &str) -> String {
    serde_json::json!({
        "listing_id": "a", "quantity": 1, "image": "debian-13",
        "name": "web", "user_data": script,
    })
    .to_string()
}

#[actix_web::test]
async fn a_machine_order_is_read_strictly() {
    let blank = order(with_script("  ")).await;
    assert_eq!(blank, (200, "None".to_string()));
    let longest = "\"".repeat(losos_market_core::Size::UserData.value());
    assert_eq!(order(with_script(&longest)).await.0, 200);
    for wrong in [
        "[]".to_string(),
        "not json".to_string(),
        r#"{"listing_id":"a","quantity":"1","image":"b","name":"c"}"#.to_string(),
        r#"{"listing_id":"a","quantity":1,"image":"b"}"#.to_string(),
        with_script(&"x".repeat(70_000)),
    ] {
        let (status, text) = order(wrong).await;
        assert_eq!(status, 400, "{text}");
        assert!(text.contains("the request body: "), "{text}");
    }
}
