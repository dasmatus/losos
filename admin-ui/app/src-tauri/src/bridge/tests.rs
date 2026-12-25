use super::*;

#[test]
fn only_the_open_boxs_setup_link_is_taken() {
    let asks = |url: &str| Bridge::asks(&url.parse().unwrap(), "https://a.local");
    assert!(asks("https://a.local/losos-app/setup"));
    assert!(!asks("https://a.local/losos-app/other"));
    assert!(!asks("https://b.local/losos-app/setup"));
    assert!(!asks("http://a.local/losos-app/setup"));
}
