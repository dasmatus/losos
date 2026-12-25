use super::*;
use alloc::string::String;
use core::time::Duration;

#[test]
fn base64_is_read_only_whole() {
    for (encoded, text) in [("", ""), ("YQ==", "a"), ("YWI=", "ab"), ("YWJj", "abc")] {
        assert_eq!(Basic::decode(encoded).unwrap(), text.as_bytes(), "{text:?}");
    }
    assert_eq!(Basic::decode("YQ"), None);
    assert_eq!(Basic::decode("Y=Q="), None);
    assert_eq!(Basic::decode("YQ*="), None);
}

#[test]
fn the_password_starts_after_the_first_colon() {
    let sent = Basic::read("basic ZXZhOmE6Yg==").unwrap();
    assert_eq!(
        (sent.name().as_str(), sent.password().as_str()),
        ("eva", "a:b")
    );
    assert!(Basic::read("Basic ZXZhOg==").is_none(), "no password");
    assert!(Basic::read("Bearer abc").is_none());
    assert!(Basic::read("Basic !!!!").is_none());
}

#[test]
fn app_passwords_are_recognised_by_shape() {
    assert!(Basic::is_app_password(&"aB3".repeat(24)));
    let shaped = String::from_utf8(alloc::vec![
        b'a', b'b', b'c', b'd', b'e', b'-', b'F', b'G', b'H', b'I', b'J', b'-', b'1', b'2', b'3',
        b'4', b'5', b'-', b'k', b'l', b'm', b'n', b'o', b'-', b'P', b'Q', b'R', b'S', b'T'
    ])
    .unwrap();
    assert!(Basic::is_app_password(&shaped));
    let long = String::from_utf8(alloc::vec![
        b'E', b'v', b'a', b'-', b'L', b'o', b'n', b'g', b'-', b'P', b'a', b's', b's', b'w', b'o',
        b'r', b'd', b'-', b'3'
    ])
    .unwrap();
    assert!(!Basic::is_app_password(&long));
    assert!(!Basic::is_app_password(&"a".repeat(71)));
    let short = String::from_utf8(alloc::vec![
        b'a', b'b', b'c', b'd', b'e', b'-', b'F', b'G', b'H', b'I', b'J', b'-', b'1', b'2', b'3',
        b'4', b'5', b'-', b'k', b'l', b'm', b'n', b'o'
    ])
    .unwrap();
    assert!(!Basic::is_app_password(&short));
}

#[test]
fn what_checked_out_is_forgotten_after_five_minutes_or_256_others() {
    let mut remembered = Remembered::<u64>::default();
    let age = |now: u64| move |at: u64| Duration::from_secs(now.saturating_sub(at));
    let key = |n: u64| {
        let mut key = [0; 32];
        key[..8].copy_from_slice(&n.to_be_bytes());
        key
    };
    remembered.remember(key(0), 0, age(0));
    assert!(remembered.recall(&key(0), age(299)));
    assert!(!remembered.recall(&key(0), age(300)));
    assert!(!remembered.recall(&key(0), age(0)), "it is gone");
    for n in 0..=256 {
        remembered.remember(key(n), n, age(n));
    }
    assert!(!remembered.recall(&key(0), age(256)));
    assert!(remembered.recall(&key(1), age(256)));
}
