use super::*;

fn plain(text: &str) -> Vec<String> {
    Words::of(text).map(|word| word.plain).collect()
}

#[test]
fn words_are_lower_case_and_without_accents() {
    assert_eq!(
        plain("Daňové PRIZNANIE, 2025!"),
        ["danove", "priznanie", "2025"]
    );
    // The same letters written with separate accents.
    assert_eq!(plain("Dan\u{30c}ove\u{301}"), ["danove"]);
    assert_eq!(plain("İstanbul Straße"), ["istanbul", "straße"]);
    assert_eq!(plain("οδός"), plain("ΟΔΌΣ"));
    assert_eq!(plain("-- \u{301} …"), [] as [&str; 0]);
}

#[test]
fn a_place_is_the_word_in_the_text() {
    let text = "(Daňové)";
    let word = Words::of(text).next().unwrap();
    assert_eq!(&text[word.place], "Daňové");
}

#[test]
fn a_long_run_of_letters_is_cut_the_same_when_typed() {
    let long = "x".repeat(5000);
    assert_eq!(plain(&long), ["x".repeat(64)]);
    let wanted = Wanted::from_typed(&long).unwrap();
    assert!(wanted.ends(&Words::of(&long).collect::<Vec<_>>()));
}

#[test]
fn a_typed_word_with_a_mark_inside_is_words_in_a_row() {
    let wanted = Wanted::from_typed("tax_Du").unwrap();
    assert_eq!(wanted.whole, ["tax"]);
    assert_eq!(wanted.beginning, "du");
    let ends = |text: &str| wanted.ends(&Words::of(text).collect::<Vec<_>>());
    assert!(ends("the tax-due"));
    assert!(!ends("taxi due"));
    assert!(!ends("tax is due"));
    assert!(!ends("due"));
    assert_eq!(Wanted::from_typed("--"), None);
}
