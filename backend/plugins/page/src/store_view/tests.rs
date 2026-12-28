use super::StoreView;

#[test]
fn a_page_is_found_by_its_word_and_kept_from_who_may_not_open_it() {
    for view in StoreView::every() {
        assert_eq!(StoreView::asked(Some(view.id()), true), view);
    }
    assert_eq!(StoreView::asked(Some("media"), false), StoreView::All);
    assert_eq!(StoreView::asked(Some("skills"), false), StoreView::Skills);
    assert_eq!(StoreView::asked(Some("nowhere"), true), StoreView::All);
    assert_eq!(StoreView::asked(None, true), StoreView::All);
}
