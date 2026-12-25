use super::*;
use alloc::vec;

#[test]
fn the_front_lists_pages_and_leaves_frames_out() {
    let pages = Pages::among(vec![
        ("_Footer.md".into(), "aa".into(), 1),
        ("Set-up.md".into(), "bb".into(), 7),
    ]);
    let clone_url = "https://box.local/x.wiki.git";
    let front = Overview::new(&pages, Permission::Write, clone_url, "main")
        .with_exists(true)
        .with_last(None);
    assert_eq!(
        front.json(),
        json!({
            "exists": true,
            "writable": true,
            "clone_url": "https://box.local/x.wiki.git",
            "branch": "main",
            "home": "Set-up",
            "updated": null,
            "pages": [{ "name": "Set-up", "title": "Set up", "path": "Set-up.md", "size": 7 }],
        })
    );
}
