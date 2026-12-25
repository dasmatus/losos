use super::ShippedPath;

#[test]
fn relative_paths_stay_inside_the_app() {
    let relative = ShippedPath::relative;
    assert_eq!(relative("./site/").as_deref(), Some("site"));
    assert_eq!(relative(".").as_deref(), Some(""));
    assert_eq!(relative("a/b").as_deref(), Some("a/b"));
    assert!(relative("../x").is_none());
    assert!(relative("a/../../x").is_none());
    assert!(relative("/etc").is_none());
    assert!(relative("~/x").is_none());
}

#[test]
fn a_folder_holds_its_own_files_only() {
    let under = ShippedPath::is_at_or_under;
    assert!(under("site/a.html", "site"));
    assert!(under("site", "site"));
    assert!(under("site", ""));
    assert!(!under("site-old/a.html", "site"));
}
