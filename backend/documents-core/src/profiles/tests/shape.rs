use crate::profiles::{Crop, Format, Kind, Part};

#[test]
fn a_format_is_told_by_its_first_bytes() {
    let told = Format::sniff;
    assert_eq!(told(b"\x89PNG\r\n\x1a\n0000"), Some(Format::Png));
    assert_eq!(told(b"\xff\xd8\xff\xe0"), Some(Format::Jpeg));
    assert_eq!(told(b"GIF89a"), Some(Format::Gif));
    assert_eq!(told(b"RIFF\0\0\0\0WEBP"), Some(Format::Webp));
    assert_eq!(told(b"RIFF\0\0\0\0WEB"), None);
    assert_eq!(told(b"<svg xmlns='http://www.w3.org/2000/svg'/>"), None);
}

#[test]
fn each_kind_gets_its_shape_from_the_middle() {
    let sides = |crop: Crop| (crop.left(), crop.top(), crop.width(), crop.height());
    let picture = Crop::fit(3000, 600, Kind::Picture.size());
    assert_eq!(sides(picture), (1200, 0, 600, 600));
    assert!(picture.shrinks(Kind::Picture.size()));
    let banner = Crop::fit(3000, 600, Kind::Banner.size());
    assert_eq!(sides(banner), (600, 0, 1800, 600));
    // A small one is cropped and never scaled up.
    let small = Crop::fit(300, 200, Kind::Banner.size());
    assert_eq!(sides(small), (0, 50, 300, 100));
    assert!(!small.shrinks(Kind::Banner.size()));
    // The thinnest still keeps a pixel.
    assert_eq!(sides(Crop::fit(1, 9, Kind::Banner.size())), (0, 4, 1, 1));
}

#[test]
fn a_part_is_a_picture_or_the_page() {
    for said in ["picture", "banner", "accolades"] {
        assert_eq!(Part::parse(said).unwrap().as_str(), said);
    }
    assert_eq!(Part::parse("name"), None);
}
