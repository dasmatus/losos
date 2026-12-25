use super::*;

#[test]
fn takes_the_body_of_a_good_answer_only() {
    let good = Docker::body(b"HTTP/1.0 200 OK\r\nContent-Type: application/json\r\n\r\n[1]");
    assert_eq!(good.unwrap(), serde_json::json!([1]));
    assert!(Docker::body(b"HTTP/1.0 503 Service Unavailable\r\n\r\n{}").is_err());
    assert!(Docker::body(b"HTTP/1.0 200 OK\r\n").is_err());
}
