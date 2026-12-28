use super::Picture;

#[test]
fn only_raster_pictures_are_served() {
    let content_type = Picture::content_type;
    assert_eq!(content_type("beds.png"), Some("image/png"));
    assert_eq!(content_type("Guides/photo.JPG"), Some("image/jpeg"));
    assert_eq!(content_type("a.webp"), Some("image/webp"));
    for other in [
        "drawing.svg",
        "page.html",
        "Home.md",
        "noextension",
        "x.png.exe",
    ] {
        assert_eq!(content_type(other), None, "{other}");
    }
}
