use super::*;
use crate::wiki::Pages;
use alloc::vec;

#[test]
fn a_page_comes_with_its_frame_and_its_changes() {
    let file = ("guides/Set-up.md".into(), "bb".into(), 5);
    let pages = Pages::among(vec![file]);
    let page = pages.named("guides/Set-up").unwrap();
    let commit = Commit::build()
        .sha("cc".into())
        .author_name("Eva".into())
        .author_email("eva@box".into())
        .date("2026-01-02".into())
        .subject("Add Set up".into())
        .body(String::new())
        .done();
    let change =
        json!({ "sha": "cc", "date": "2026-01-02", "author": "Eva", "subject": "Add Set up" });
    let history = [commit];
    let view = PageView::new(page, "dd", "Water".into())
        .with_history(&history)
        .with_sidebar(Some(("_Sidebar", "Links".into())))
        .with_footer(None);
    assert_eq!(
        view.json(),
        json!({
            "name": "guides/Set-up",
            "title": "Set up",
            "path": "guides/Set-up.md",
            "sha": "bb",
            "commit": "dd",
            "text": "Water",
            "updated": change,
            "history": [change],
            "sidebar": "Links",
            "sidebar_page": "_Sidebar",
            "footer": null,
            "footer_page": null,
        })
    );
}
