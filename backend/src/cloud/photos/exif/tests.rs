use super::*;
use exif::experimental::Writer;
use exif::{Field as ExifField, Rational};

fn ascii(tag: Tag, s: &str) -> ExifField {
    ExifField {
        tag,
        ifd_num: In::PRIMARY,
        value: Value::Ascii(vec![s.as_bytes().to_vec()]),
    }
}

fn rationals(tag: Tag, v: &[(u32, u32)]) -> ExifField {
    ExifField {
        tag,
        ifd_num: In::PRIMARY,
        value: Value::Rational(
            v.iter()
                .map(|&(num, denom)| Rational { num, denom })
                .collect(),
        ),
    }
}

fn block(fields: &[ExifField]) -> Vec<u8> {
    let mut w = Writer::new();
    for f in fields {
        w.push_field(f);
    }
    let mut out = std::io::Cursor::new(Vec::new());
    w.write(&mut out, false).unwrap();
    out.into_inner()
}

#[test]
fn a_cameras_tags_become_a_summary_and_a_list() {
    let raw = block(&[
        ascii(Tag::Make, "NIKON CORPORATION"),
        ascii(Tag::Model, "NIKON D5"),
        ascii(Tag::DateTimeOriginal, "2019:06:08 10:12:31"),
        rationals(Tag::ExposureTime, &[(1, 250)]),
        rationals(Tag::FNumber, &[(28, 10)]),
        rationals(Tag::FocalLength, &[(50, 1)]),
        ascii(Tag::GPSLatitudeRef, "N"),
        rationals(Tag::GPSLatitude, &[(48, 1), (8, 1), (36, 1)]),
        ascii(Tag::GPSLongitudeRef, "E"),
        rationals(Tag::GPSLongitude, &[(17, 1), (6, 1), (0, 1)]),
    ]);
    let (s, fields) = read(Some(&raw), 4000, 3000);
    assert_eq!(s.taken().as_deref(), Some("2019-06-08T10:12:31"));
    assert_eq!(s.camera().as_deref(), Some("NIKON D5"));
    assert_eq!(s.exposure().as_deref(), Some("1/250 s"));
    assert_eq!(s.aperture().as_deref(), Some("f/2.8"));
    assert_eq!(s.focal().as_deref(), Some("50 mm"));
    assert!((s.lat().unwrap() - 48.143_333).abs() < 1e-4);
    assert!((s.lon().unwrap() - 17.1).abs() < 1e-4);
    assert_eq!((s.width(), s.height()), (4000, 3000));
    let names: Vec<&str> = fields.iter().map(|f| f.name().as_str()).collect();
    assert!(
        names.contains(&"Make") && names.contains(&"GPSLatitude"),
        "{names:?}"
    );
    let gps = fields.iter().find(|f| *f.name() == "GPSLatitude").unwrap();
    assert_eq!(*gps.group(), "place");
}

#[test]
fn a_picture_without_tags_still_has_its_size() {
    let (s, fields) = read(None, 640, 480);
    assert_eq!((s.width(), s.height(), s.taken()), (640, 480, &None));
    assert_eq!(fields, [] as [crate::cloud::photos::exif::Field; 0]);
    let (s, _) = read(Some(b"not exif"), 1, 1);
    assert_eq!(*s.camera(), None);
}

#[test]
fn half_a_position_or_an_unset_clock_is_nothing() {
    let raw = block(&[
        ascii(Tag::DateTimeOriginal, "0000:00:00 00:00:00"),
        ascii(Tag::GPSLatitudeRef, "S"),
        rationals(Tag::GPSLatitude, &[(33, 1), (52, 1), (0, 1)]),
    ]);
    let (s, _) = read(Some(&raw), 1, 1);
    assert_eq!((s.taken(), s.lat(), s.lon()), (&None, None, None));
}

#[test]
fn the_tags_left_out_go_by_the_readers_names() {
    for tag in [
        Tag::MakerNote,
        Tag::JPEGInterchangeFormat,
        Tag::JPEGInterchangeFormatLength,
        Tag::ExifVersion,
        Tag::FlashpixVersion,
        Tag::InteroperabilityIndex,
        Tag::InteroperabilityVersion,
        Tag::ComponentsConfiguration,
        Tag::StripOffsets,
        Tag::StripByteCounts,
    ] {
        assert!(!Field::listed(&tag.to_string(), None), "{tag}");
    }
    assert_eq!(Tag::Make.to_string(), "Make");
    assert_eq!(Tag::Model.to_string(), "Model");
}
