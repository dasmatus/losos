use super::{PlainText, ReadLimit};

#[test]
fn text_is_clipped_on_a_character_boundary() {
    let text = PlainText::clip("ž".repeat(ReadLimit::Text as usize));
    assert!(text.len() <= ReadLimit::Text as usize);
    assert!(text.chars().all(|letter| letter == 'ž'));
}

#[test]
fn only_a_cut_character_is_forgiven() {
    assert!(PlainText::starts_like_text("Café".as_bytes()));
    assert!(!PlainText::starts_like_text(b"Caf\xc3"));
    assert!(!PlainText::starts_like_text(b"a\0b"));
    let mut head = "a".repeat(ReadLimit::Sniff as usize - 1).into_bytes();
    head.push(0xc3);
    assert!(PlainText::starts_like_text(&head));
    assert_eq!(PlainText::of(b"a\0b"), None);
    assert_eq!(PlainText::kept(" \n".into()), None);
}
