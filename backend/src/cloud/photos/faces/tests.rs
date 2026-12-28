use super::*;

#[test]
fn points_already_on_the_template_copy_the_pixels_through() {
    // A picture that is the template's own frame: the transform is the
    // identity, so the input is the picture itself.
    let img = RgbImage::from_fn(112, 112, |x, y| {
        image::Rgb([
            u8::try_from(x).unwrap_or(0),
            u8::try_from(y).unwrap_or(0),
            7,
        ])
    });
    let out = align(&img, &Alignment::template());
    assert_eq!(out[[0, 0, 40, 30]].round().to_bits(), 30.0f32.to_bits());
    assert_eq!(out[[0, 1, 40, 30]].round().to_bits(), 40.0f32.to_bits());
    assert_eq!(out[[0, 2, 40, 30]].round().to_bits(), 7.0f32.to_bits());
}

#[test]
fn a_face_twice_the_size_is_scaled_down() {
    let img = RgbImage::from_fn(224, 224, |x, y| {
        image::Rgb([
            u8::try_from(x / 2).unwrap_or(0),
            u8::try_from(y / 2).unwrap_or(0),
            0,
        ])
    });
    let doubled = Alignment::template().map(|[x, y]| [x * 2.0, y * 2.0]);
    let out = align(&img, &doubled);
    assert!((out[[0, 0, 60, 50]] - 50.0).abs() <= 1.0);
    assert!((out[[0, 1, 60, 50]] - 60.0).abs() <= 1.0);
}
