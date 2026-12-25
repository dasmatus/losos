use super::{Made, Source};

#[test]
fn the_name_is_encoded_for_the_header() {
    assert_eq!(
        Made::encoded_name("Záhrada a-b_c.pdf"),
        "Z%C3%A1hrada%20a-b_c.pdf"
    );
}

#[test]
fn names_lose_what_is_not_theirs() {
    assert_eq!(Source::stem("Plan.v2.paper"), "Plan.v2");
    assert_eq!(Source::stem("Plan"), "Plan");
    assert_eq!(Source::member("./media/tent.png"), "tent.png");
    assert!(Source::has_pages("md") && !Source::has_pages("grid"));
}

#[test]
fn only_a_pdf_is_a_pdf() {
    assert_eq!(Made::check(b"%PDF-1.7"), Ok(()));
    assert_eq!(Made::check(b"Traceback"), Err("the maker gave no PDF"));
}
