use super::Fold;

fn tag(html: &str) -> &str {
    &html[..html.find('>').unwrap_or(html.len())]
}

#[test]
fn the_first_fold_is_open_and_a_later_one_folded() {
    let open = Fold::open("Name").render().into_string();
    let folded = Fold::folded("Reaching it").render().into_string();
    assert!(tag(&open).starts_with("<details") && tag(&open).contains(" open"));
    assert!(!tag(&folded).contains(" open"), "{folded}");
    assert!(open.contains("data-fold=\"Name\"") && open.contains("<summary"));
    assert!(
        open.contains(">Name</h2>"),
        "the title heads the summary: {open}"
    );
}
