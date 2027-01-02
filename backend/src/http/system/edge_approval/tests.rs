use losos_sign_in_core::token::Token;
use serde_json::json;

use super::EdgeApproval;
use crate::http::routes_store::graph::test_box::joined::Gateway;
use crate::http::routes_store::graph::test_box::TestBox;

fn ask() -> Token {
    Token::parse(&"a".repeat(43)).unwrap()
}

#[actix_web::test]
async fn nobody_else_is_taken_for_the_person_at_the_page() {
    let here = TestBox::joined("edge-approval");
    let path = "/api/edge/approval";
    let key = [("Authorization", format!("Bearer {}", "0".repeat(64)))]
        .map(|(name, value)| (name.to_string(), value));
    let asked = json!({ "ask": ask().expose() });
    let (status, said) = here.send(&key, path, &asked).await;
    assert_eq!((status, &said["code"]), (409, &json!("secondStep")));

    let (status, _) = here.send(&key, path, &json!({ "ask": "short" })).await;
    assert_eq!(status, 400);
    assert_eq!(here.send(&TestBox::edge(), path, &asked).await.0, 403);
}

#[test]
fn the_approval_goes_to_the_gateway_behind_the_hash() {
    let url = EdgeApproval::back(Gateway::Url.text(), &ask(), "anna", "c0de");
    let tail = format!("#box/{}/c0de/anna", "a".repeat(43));
    assert_eq!(url, format!("http://office.local:8443/manage/{tail}"));
}
