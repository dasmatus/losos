use super::*;

#[test]
fn the_last_page_holds_the_newest_row() {
    for (count, query) in [(-1, ""), (0, ""), (1, ""), (30, ""), (31, "?page=1")] {
        assert_eq!(Limit::last_page_query(count), query, "{count}");
    }
    assert_eq!(Limit::last_page_query(61), "?page=2");
}

#[test]
fn only_a_full_page_has_one_after_it() {
    assert!(!Limit::fills_page(0));
    assert!(!Limit::fills_page(29));
    assert!(Limit::fills_page(30));
}
