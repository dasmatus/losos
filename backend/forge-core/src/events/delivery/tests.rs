use super::*;

#[test]
fn a_delivery_says_how_long_its_body_is_and_reads_the_status() {
    let request = Delivery::request("{\"a\":\"é\"}");
    assert!(request.starts_with("POST /events HTTP/1.1\r\n"));
    assert!(request.contains("\r\nContent-Length: 10\r\n"));
    assert!(request.ends_with("\r\n\r\n{\"a\":\"é\"}"));
    assert_eq!(Delivery::taken(b"HTTP/1.1 204"), Ok(()));
    assert_eq!(Delivery::taken(b"HTTP/1.1 503"), Err("answered 503".into()));
}
