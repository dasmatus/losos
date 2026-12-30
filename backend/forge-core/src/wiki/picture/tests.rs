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

#[test]
fn a_picture_of_another_site_is_known_by_its_bytes() {
    let told = Picture::told_by_bytes;
    assert_eq!(told(b"\x89PNG\r\n\x1a\nrest"), Some("image/png"));
    assert_eq!(told(b"\xff\xd8\xff\xe0"), Some("image/jpeg"));
    assert_eq!(told(b"GIF89a"), Some("image/gif"));
    assert_eq!(told(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
    assert_eq!(told(b"\0\0\0\x1cftypavif"), Some("image/avif"));
    for other in [&b""[..], b"<svg xmlns=", b"<!doctype html>", b"RIFF"] {
        assert_eq!(told(other), None);
    }
}
