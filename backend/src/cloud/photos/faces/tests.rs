use super::*;

fn found(score: f32, rect: [f32; 4]) -> Found {
    Found {
        score,
        rect,
        points: [[0.0; 2]; 5],
    }
}

#[test]
fn squares_cover_a_side_with_overlap() {
    assert_eq!(tiles(500), [0]);
    assert_eq!(tiles(640), [0]);
    assert_eq!(tiles(1280), [0, 320, 640]);
    assert_eq!(tiles(900), [0, 130, 260]);
}

#[test]
fn overlapping_finds_keep_the_best() {
    let kept = suppress(vec![
        found(0.85, [10.0, 10.0, 100.0, 100.0]),
        found(0.95, [12.0, 12.0, 100.0, 100.0]),
        found(0.9, [300.0, 10.0, 80.0, 80.0]),
    ]);
    let scores: Vec<f32> = kept.iter().map(|f| f.score).collect();
    assert_eq!(scores, [0.95, 0.9]);
}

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
    let out = align(&img, &TEMPLATE);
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
    let doubled = TEMPLATE.map(|[x, y]| [x * 2.0, y * 2.0]);
    let out = align(&img, &doubled);
    assert!((out[[0, 0, 60, 50]] - 50.0).abs() <= 1.0);
    assert!((out[[0, 1, 60, 50]] - 60.0).abs() <= 1.0);
}

#[test]
fn embeddings_survive_the_database() {
    let v = normalised(vec![3.0, 4.0]);
    assert_eq!(v, [0.6, 0.8]);
    assert_eq!(from_blob(&to_blob(&v)), v);
    assert!((cosine(&v, &v) - 1.0).abs() < 1e-6);
}
