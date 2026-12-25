use super::*;

#[test]
fn a_channels_topic_is_told_from_the_others() {
    let lounge = Reference::channel("lounge");
    assert_eq!(lounge, "channel:lounge");
    assert!(Reference::is_channel(Some(&lounge)));
    let post = Reference::article("eva", "hello");
    assert_eq!(post, "blog:eva/hello");
    assert!(!Reference::is_channel(Some(&post)));
    assert!(!Reference::is_channel(None));
}
