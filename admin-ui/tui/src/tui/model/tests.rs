use super::*;

#[test]
fn wrap_breaks_on_words_and_splits_long_ones() {
    assert_eq!(wrap("one two three", 7), vec!["one two", "three"]);
    assert_eq!(wrap("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
    assert_eq!(wrap("a\nb", 10), vec!["a", "b"]);
    assert_eq!(wrap("", 10), vec![""]);
}

#[test]
fn truncate_and_pad_count_columns() {
    assert_eq!(truncate("Úložisko", 4), "Úlo…");
    assert_eq!(pad("ab", 4), "ab  ");
    assert_eq!(pad("abcdef", 4), "ab… ");
}

#[test]
fn rows_are_numbered_across_sections() {
    let model = PaneModel::new("T", "").with(vec![
        Section::new("a").rows(vec![Row::new("1", "one"), Row::new("2", "two")]),
        Section::new("b").rows(vec![Row::new("3", "three")]),
    ]);
    let (lines, count) = model.layout(60, Some(2));
    assert_eq!(count, 3);
    let selected: Vec<&Line> = lines.iter().filter(|l| l.bg == C::AccentWash).collect();
    assert_eq!(selected.len(), 1);
    assert!(selected[0].spans.iter().any(|s| s.text == "three"));
}
