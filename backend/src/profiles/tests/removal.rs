use super::*;

#[test]
fn a_change_for_someone_taken_off_meanwhile_leaves_nothing() {
    let (dir, profiles) = store();
    let png = encode(
        &DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 40, Rgb([1, 2, 3]))),
        ImageFormat::Png,
    );
    // The upload was decoded while eva was still listed; by the time it
    // is stored she is not.
    let picture = normalize(Kind::Picture, &png).unwrap();
    let said = profiles
        .put_normalized("eva", Kind::Picture, picture, || Ok(false))
        .unwrap_err();
    assert!(
        said.downcast_ref::<crate::people::Refused>().is_some(),
        "{said}"
    );
    let said = profiles
        .set_details(
            "eva",
            &Details {
                pronouns: Some("she/her".into()),
                ..Details::default()
            },
            || Ok(false),
        )
        .unwrap_err();
    assert!(
        said.downcast_ref::<crate::people::Refused>().is_some(),
        "{said}"
    );
    assert!(files(&dir).is_empty(), "{:?}", files(&dir));
    assert!(!profiles.all().unwrap().contains_key("eva"));
}

#[test]
fn a_refused_upload_leaves_the_old_picture() {
    let (_d, profiles) = store();
    let png = encode(
        &DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 40, Rgb([1, 2, 3]))),
        ImageFormat::Png,
    );
    let before = profiles.put_image("eva", Kind::Picture, &png).unwrap();
    assert!(profiles
        .put_image("eva", Kind::Picture, b"GIF89a broken")
        .is_err());
    assert_eq!(profiles.get("eva").unwrap(), before);
    let v = before.picture.unwrap().version;
    assert!(profiles
        .read_image("eva", Kind::Picture, v)
        .unwrap()
        .is_some());
}

#[test]
fn a_name_that_is_not_one_never_becomes_a_path() {
    let (_d, profiles) = store();
    assert!(profiles.read_image("../state", Kind::Picture, 1).is_err());
    assert!(profiles
        .put_image("../../etc/x", Kind::Banner, b"")
        .is_err());
}

#[test]
fn forgetting_a_person_takes_their_files_too() {
    let (dir, profiles) = store();
    let png = encode(
        &DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 40, Rgb([1, 2, 3]))),
        ImageFormat::Png,
    );
    profiles.put_image("eva", Kind::Picture, &png).unwrap();
    profiles.put_image("eva", Kind::Banner, &png).unwrap();
    let oma = profiles.put_image("oma", Kind::Picture, &png).unwrap();
    profiles.forget("eva").unwrap();
    let oma = oma.picture.unwrap().version;
    assert_eq!(files(&dir), [format!("{oma}.picture")]);
    assert!(!profiles.all().unwrap().contains_key("eva"));
}
