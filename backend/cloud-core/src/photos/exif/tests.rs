use super::*;
use alloc::string::ToString;
use alloc::vec;

fn ratio(numerator: f64, denominator: f64) -> Reading {
    Reading {
        kind: Kind::Ratios(vec![Some(numerator / denominator)]),
        shown: String::new(),
        whole: None,
    }
}

fn exposure(numerator: f64, denominator: f64) -> Option<String> {
    Summary::sized(1, 1)
        .with(&|wanted| (wanted == Wanted::ExposureTime).then(|| ratio(numerator, denominator)))
        .into_exposure()
}

#[test]
fn the_make_is_said_once() {
    assert_eq!(
        Summary::camera_name(Some("Canon".into()), Some("Canon EOS R6".into())).as_deref(),
        Some("Canon EOS R6")
    );
    assert_eq!(
        Summary::camera_name(Some("Apple".into()), Some("iPhone 15".into())).as_deref(),
        Some("Apple iPhone 15")
    );
}

#[test]
fn a_short_exposure_is_rounded_as_the_standard_library_rounds() {
    for denominator in [1.5, 2.5, 3.4, 250.0, 8000.0, 4_294_967_295.0] {
        assert_eq!(
            exposure(1.0, denominator),
            Some(std::format!("1/{} s", (1.0 / (1.0 / denominator)).round()))
        );
    }
    assert_eq!(exposure(30.0, 1.0).as_deref(), Some("30 s"));
    assert_eq!(exposure(5.0, 2.0).as_deref(), Some("2.5 s"));
}

#[test]
fn a_value_is_trimmed_grouped_and_cut() {
    let make = Field::new(Block::Tiff, "Make".to_string(), " \"NIKON\" ").unwrap();
    assert_eq!(
        (make.group().as_str(), make.value().as_str()),
        ("camera", "NIKON")
    );
    assert_eq!(Field::new(Block::Gps, "GPSLatitude".into(), "\"\""), None);
    let long = Field::new(Block::Exif, "UserComment".into(), &"a".repeat(201)).unwrap();
    assert_eq!(long.value().chars().count(), 201);
    assert!(long.value().ends_with('…'));
    assert!(!Field::listed("MakerNote", None));
    assert!(Field::listed("SceneType", Some(64)));
    assert!(!Field::listed("SceneType", Some(65)));
}
