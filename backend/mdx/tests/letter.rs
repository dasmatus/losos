//! `<LetterPart>`: the blocks a letter template places on its first page.

use losos_mdx::{render, Flavour, Plain};

#[test]
fn a_letter_part_is_a_marked_block_and_an_unknown_part_is_refused() {
    let page = render(
        "<LetterPart part=\"address\">\n\nFrau\\\nErika Beispiel\n\n</LetterPart>\n",
        Flavour::Mdx,
        &Plain,
    )
    .expect("reads");
    assert!(page.problems.is_empty(), "{:?}", page.problems);
    assert!(
        page.html
            .contains("data-letter-part=\"address\" class=\"letter-part letter-address\""),
        "{}",
        page.html
    );
    assert!(page.html.contains("Frau<br>"), "{}", page.html);
    let bad = render(
        "<LetterPart part=\"window\">x</LetterPart>\n",
        Flavour::Mdx,
        &Plain,
    )
    .expect("reads");
    assert!(!bad.problems.is_empty());
}
