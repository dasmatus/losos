use super::*;
use alloc::format;

fn marked(text: &str, typed: &str) -> Option<String> {
    let typed: Vec<String> = typed.split_whitespace().map(String::from).collect();
    let wanted = Wanted::from_terms(&typed);
    let marked = Passage::find(text, &wanted, || false)?.marked();
    Some(marked.replace('\u{2}', "[").replace('\u{3}', "]"))
}

#[test]
fn a_short_text_is_shown_whole() {
    assert_eq!(
        marked("(Daňové priznanie) 2025.", "prizn danove").unwrap(),
        "([Daňové] [priznanie]) 2025."
    );
}

#[test]
fn a_long_text_is_cut_around_the_most_matches() {
    let far = "word ".repeat(40);
    let text = format!("tax {far}the tax return is due {far}");
    let shown = marked(&text, "tax due").unwrap();
    assert!(shown.starts_with('…') && shown.ends_with('…'), "{shown}");
    assert!(shown.contains("the [tax] return is [due] word"), "{shown}");
    assert_eq!(Words::of(&shown).count(), 14);
}

#[test]
fn one_word_that_answers_two_typed_ones_is_marked_once() {
    assert_eq!(marked("danove", "da danove").unwrap(), "[danove]");
}

#[test]
fn words_in_a_row_are_one_mark() {
    assert_eq!(
        marked("def tax_due(x):", "tax_due").unwrap(),
        "def [tax_due](x):"
    );
    assert_eq!(marked("tax is due", "tax_due"), None);
    assert_eq!(marked("only tax", "tax due"), None);
}

#[test]
fn a_typed_word_of_more_parts_than_are_shown_is_marked_whole() {
    let parts = "a_b_c_d_e_f_g_h_i_j_k_l_m_n_o_p";
    let text = format!("{} {parts} {}", "x ".repeat(30), "y ".repeat(30));
    let shown = marked(&text, parts).unwrap();
    assert!(shown.contains(&format!("[{parts}]")), "{shown}");
}

/// A file of encoded data is one word, or has none between two words.
#[test]
fn a_very_long_word_or_gap_is_shortened() {
    let long = "f".repeat(100_000);
    let gap = "-".repeat(100_000);
    let shown = marked(&format!("tax {long} {gap} due {long}"), "tax fff").unwrap();
    assert!(shown.starts_with("[tax] [fff"), "{}", shown.len());
    assert!(shown.len() < 1500, "{}", shown.len());
}

/// Four hundred thousand matches, of which only those shown may be held.
#[test]
fn a_text_that_is_all_matches_is_shown_from_its_start() {
    let shown = marked(&"1 ".repeat(400_000), "1 1 2").map(|_| ());
    assert_eq!(shown, None);
    let shown = marked(&"1 ".repeat(400_000), "1").unwrap();
    assert_eq!(shown, format!("{}…", ["[1]"; 14].join(" ")));
}

#[test]
fn characters_that_would_read_as_marks_are_left_out() {
    let shown = marked("ab \u{2}wrong words\u{3} here milk after", "milk").unwrap();
    assert_eq!(shown, "ab wrong words here [milk] after");
}

#[test]
fn a_text_is_not_read_past_the_time_there_is() {
    let wanted = Wanted::from_terms(&["1".into(), "2".into()]);
    let text = "1 ".repeat(10_000) + "2";
    assert!(Passage::find(&text, &wanted, || true).is_none());
    assert!(Passage::find(&text, &wanted, || false).is_some());
}
