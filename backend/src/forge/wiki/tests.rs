use super::*;

#[test]
fn names_titles_and_files() {
    assert_eq!(name_for("Getting started"), "Getting-started");
    assert_eq!(name_for("  What's  new?  "), "What's-new");
    assert_eq!(name_for("a/b\\c:d"), "abcd");
    assert_eq!(name_for("..."), "");
    assert_eq!(title_of("guides/Getting-started"), "Getting started");
    assert_eq!(page_name("Home.md"), Some("Home"));
    assert_eq!(page_name("guides/Setup.MD"), Some("guides/Setup"));
    assert_eq!(page_name("Notes.markdown"), Some("Notes"));
    assert_eq!(page_name("logo.png"), None);
    assert_eq!(page_name(".gitea/x.md"), None);
    assert!(listed("Home") && !listed("_Sidebar") && !listed("guides/_Footer"));
    assert_eq!(clean_name("/guides/Setup/").unwrap(), "guides/Setup");
    for bad in [
        "", "../x", "a/../b", ".hidden", "a//b", "-flag", "a\\b", "a\0b",
    ] {
        assert!(clean_name(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn only_raster_pictures_are_served() {
    assert_eq!(picture_type("beds.png"), Some("image/png"));
    assert_eq!(picture_type("Guides/photo.JPG"), Some("image/jpeg"));
    assert_eq!(picture_type("a.webp"), Some("image/webp"));
    for other in [
        "drawing.svg",
        "page.html",
        "Home.md",
        "noextension",
        "x.png.exe",
    ] {
        assert_eq!(picture_type(other), None, "{other}");
    }
}
