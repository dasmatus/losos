use super::Text;
use alloc::string::String;
use alloc::vec;

#[test]
fn wrap_breaks_at_spaces_and_keeps_long_words_whole() {
    assert_eq!(Text::wrap("one two three", 7), vec!["one two", "three"]);
    assert_eq!(
        Text::wrap("a verylongword b", 4),
        vec!["a", "verylongword", "b"]
    );
    assert_eq!(Text::wrap("", 10), [] as [String; 0]);
}
