use super::*;

#[test]
fn like_is_case_insensitive_with_wildcards() {
    assert!(Like::matches("%.JPG", "holiday.jpg"));
    assert!(Like::matches("a_c", "abc"));
    assert!(!Like::matches("a_c", "ac"));
    assert!(Like::matches("%", ""));
    assert!(Like::matches("%ab%cd%", "xxabyycdzz"));
    assert!(!Like::matches("%ab%cd", "xxabyycdzz"));
    assert!(Like::matches("a%%b", "ab"));
    assert!(!Like::matches("", "a"));
}

#[test]
fn many_wildcards_that_fail_are_not_slow() {
    let pattern = std::format!("{}b", "%a".repeat(40));
    let text = "a".repeat(200);
    let started = std::time::Instant::now();
    assert!(!Like::matches(&pattern, &text));
    assert!(started.elapsed() < std::time::Duration::from_secs(1));
}
