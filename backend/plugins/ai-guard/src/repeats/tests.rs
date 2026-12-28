use super::Repeats;

#[test]
fn a_sentence_said_again_is_cut_before_it() {
    let text = "Okay, I'm ready. I'm on the LosOS box. I'm ready to answer your questions with a few sentences. \
                    I'm ready to answer your questions with a few sentences. I'm ready to answer your";
    let at = Repeats::cut(text).expect("a loop");
    assert_eq!(
        &text[..at],
        "Okay, I'm ready. I'm on the LosOS box. I'm ready to answer your questions with a few sentences. "
    );
}

#[test]
fn short_sentences_and_different_ones_may_come_back() {
    assert_eq!(
        Repeats::cut("Yes. The beds face south. Yes. Water them daily."),
        None
    );
    assert_eq!(
        Repeats::cut("Water the beds. Water the tomatoes every morning."),
        None
    );
    assert_eq!(Repeats::cut(""), None);
}

#[test]
fn the_same_words_over_and_over_are_cut_to_one_copy() {
    let text = "Steps: the box the box the box the box the box ";
    let at = Repeats::cut(text).expect("a loop");
    assert!(text[..at].ends_with("the box "), "{}", &text[..at]);
    assert!(!text[..at].contains("the box the box the box"));
}

#[test]
fn a_repeated_line_in_a_list_is_cut() {
    let text =
        "- Buy seeds for the beds\n- Water the beds each morning\n- Buy seeds for the beds\n";
    let at = Repeats::cut(text).expect("a loop");
    assert_eq!(
        &text[..at],
        "- Buy seeds for the beds\n- Water the beds each morning\n"
    );
}

#[test]
fn slovak_and_dashes_are_not_a_loop() {
    assert_eq!(
        Repeats::cut("Záhony sú na juh. Paradajky sa polievajú ráno."),
        None
    );
    assert_eq!(Repeats::cut("------------------------------"), None);
}
