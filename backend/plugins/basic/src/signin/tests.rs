use super::*;
use alloc::vec;

#[test]
fn the_session_is_read_off_the_cookie() {
    let cookies = vec![
        "other=1; Path=/".to_string(),
        "losos_session=abc123; Domain=box.local; Path=/; Secure; HttpOnly; SameSite=Lax"
            .to_string(),
    ];
    assert_eq!(session_of(&cookies).as_deref(), Some("abc123"));
    assert_eq!(session_of(&["losos_session=; Max-Age=0".to_string()]), None);
}

#[test]
fn keys_have_one_shape() {
    assert!(well_formed(&"a".repeat(64)));
    assert!(!well_formed(&"g".repeat(64)));
    assert!(!well_formed("abc"));
}
