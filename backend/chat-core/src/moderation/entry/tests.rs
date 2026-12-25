use super::Entry;
use alloc::format;

#[test]
fn the_log_is_read_newest_first_past_a_broken_line() {
    let first = Entry::new(1, "mo", "mute", Some("eva"), &"x".repeat(400));
    let last = Entry::new(2, "mo", "unmute", Some("eva"), "");
    let log = format!("{}\nhalf a li\n{}\n", first.line(), last.line());
    assert_eq!(first.detail.len(), 300);
    assert_eq!(Entry::newest(&log, 9), [last.clone(), first]);
    assert_eq!(Entry::newest(&log, 1), [last]);
}
