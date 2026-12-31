use super::Writing;

#[test]
fn the_rule_follows_the_prompt_it_is_added_to() {
    let prompt = Writing::with("You are a reviewer.\n");
    assert!(prompt.starts_with("You are a reviewer.\n\n"), "{prompt}");
    assert!(prompt.ends_with(Writing::rule()), "{prompt}");
}

#[test]
fn the_rule_names_the_font_and_stays_short() {
    let rule = Writing::rule();
    assert!(rule.contains("Slop Sans"), "{rule}");
    // A box with two old cores reads it with every ask.
    assert!(rule.split_whitespace().count() <= 60, "{rule}");
}
