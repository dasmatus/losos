use super::*;

#[test]
fn a_page_comes_with_its_frame_and_its_changes() {
    let page = Page {
        name: "guides/Set-up".into(),
        path: "guides/Set-up.md".into(),
        oid: "bb".into(),
        size: 5,
    };
    let commit = Commit {
        sha: "cc".into(),
        author_name: "Eva".into(),
        author_email: "eva@box".into(),
        date: "2026-01-02".into(),
        subject: "Add Set up".into(),
        body: String::new(),
    };
    let change =
        json!({ "sha": "cc", "date": "2026-01-02", "author": "Eva", "subject": "Add Set up" });
    let view = PageView {
        page: &page,
        commit: "dd",
        text: "Water".into(),
        history: &[commit],
        sidebar: Some(("_Sidebar", "Links".into())),
        footer: None,
    };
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
