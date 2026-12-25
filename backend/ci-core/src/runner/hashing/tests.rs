use super::HashPatterns;

#[test]
fn an_exclusion_wins_wherever_it_stands() {
    let patterns = ["!./vendor/**".into(), "**/Cargo.lock".into()];
    let patterns = HashPatterns(&patterns);
    assert!(patterns.take("a/Cargo.lock"));
    assert!(!patterns.take("vendor/a/Cargo.lock"));
    assert!(!patterns.take("a/Cargo.toml"));
    assert!(!HashPatterns(&[]).take("a"));
}
