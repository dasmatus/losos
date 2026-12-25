use super::*;
use alloc::string::ToString;

#[test]
fn nothing_changed_is_an_empty_list() {
    let mut s = Fake::new();
    assert_eq!(
        cmd_list(&mut s).unwrap(),
        json!({ "pages": {}, "style": null })
    );
}

#[test]
fn a_saved_page_is_listed_as_its_html_and_committed_with_its_default() {
    let mut s = Fake::new();
    let list = Put::cmd_put(
        &mut s,
        "overview",
        "# Hi\r\n\r\n<Apps hideStorage />",
        &admin(),
    )
    .unwrap();
    let html = list["pages"]["overview"]["html"].as_str().unwrap();
    assert!(html.contains("<h1 id=\"hi\">Hi</h1>"), "{html}");
    assert!(html.contains("data-block=\"Apps\""), "{html}");
    assert_eq!(list["pages"]["overview"]["by"], "matus");
    assert_eq!(list["pages"]["overview"]["at"], "2027-01-15T08:00:00Z");
    assert_eq!(s.files["overview.mdx"], "# Hi\n\n<Apps hideStorage />\n");
    assert_eq!(
        s.files["defaults/overview.mdx"],
        "<BoxName />\n\n<Apps />\n"
    );
    assert_eq!(s.commits.len(), 1);
    assert_eq!(s.commits[0].1, "Change the Overview page");
    Put::cmd_put(&mut s, "overview", "<Apps />", &admin()).unwrap();
    assert_eq!(s.commits[1].1, "Edit the Overview page");
}

#[test]
fn a_page_with_a_problem_is_refused_and_nothing_is_written() {
    let mut s = Fake::new();
    let e = Put::cmd_put(&mut s, "overview", "<Apps />\n\n<Script />\n", &admin()).unwrap_err();
    assert!(e.downcast_ref::<Invalid>().is_some());
    assert!(e.to_string().contains("line 3, column 1"), "{e}");
    let e = Put::cmd_put(&mut s, "overview", "{alert(1)}", &admin()).unwrap_err();
    assert!(e.to_string().contains("expressions"), "{e}");
    let e = Put::cmd_put(&mut s, "overview", "<Apps>\n\ntext\n", &admin()).unwrap_err();
    assert!(e.downcast_ref::<Invalid>().is_some(), "{e}");
    assert_eq!(
        s.commits,
        [] as [(
            alloc::string::String,
            alloc::string::String,
            alloc::vec::Vec<alloc::string::String>
        ); 0]
    );
}

#[test]
fn only_pages_blocks_json_lists_are_taken() {
    let mut s = Fake::new();
    for id in ["mail", "../etc/passwd", "Overview", "a/b", ""] {
        let e = Put::cmd_put(&mut s, id, "x", &admin()).unwrap_err();
        assert!(e.downcast_ref::<NoSuchPage>().is_some(), "{id}: {e}");
        assert!(cmd_get(&mut s, id)
            .unwrap_err()
            .downcast_ref::<NoSuchPage>()
            .is_some());
    }
    assert_eq!(
        s.commits,
        [] as [(
            alloc::string::String,
            alloc::string::String,
            alloc::vec::Vec<alloc::string::String>
        ); 0]
    );
}
