use super::*;

#[test]
fn the_mode_is_written_lowercase() {
    assert_eq!(serde_json::to_string(&Mode::Test).unwrap(), "\"test\"");
    assert_eq!(Mode::Live.to_string(), "live");
}
