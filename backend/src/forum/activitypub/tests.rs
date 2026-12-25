use super::*;

#[test]
fn curl_is_not_pointed_at_the_lan() {
    let curl = Curl {
        allow_private: false,
        timeout: Duration::from_secs(1),
    };
    assert!(curl.target("http://example.com/").is_err());
    assert!(curl.target("https://127.0.0.1/").is_err());
}
