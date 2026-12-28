use super::detect::Found;
use super::*;
use alloc::vec;
use alloc::vec::Vec;

fn found(score: f32, rect: [f32; 4]) -> Found {
    Found::build()
        .score(score)
        .rect(rect)
        .points([[0.0; 2]; 5])
        .done()
}

#[test]
fn squares_cover_a_side_with_overlap() {
    assert_eq!(Detector::tiles(500), [0]);
    assert_eq!(Detector::tiles(640), [0]);
    assert_eq!(Detector::tiles(1280), [0, 320, 640]);
    assert_eq!(Detector::tiles(900), [0, 130, 260]);
}

#[test]
fn overlapping_finds_keep_the_best() {
    let kept = Detector::suppress(vec![
        found(0.85, [10.0, 10.0, 100.0, 100.0]),
        found(0.95, [12.0, 12.0, 100.0, 100.0]),
        found(0.9, [300.0, 10.0, 80.0, 80.0]),
    ]);
    let scores: Vec<f32> = kept.iter().map(Found::score).collect();
    assert_eq!(scores, [0.95, 0.9]);
}

#[test]
fn a_sure_cell_is_a_face_in_the_pictures_own_pixels() {
    let mut points = [0.0; 20];
    points[10] = 0.5;
    let head = Head::build()
        .stride(32)
        .scores(&[0.1, 1.0])
        .objects(&[1.0, 1.0])
        .boxes(&[0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 0.0, 0.0])
        .points(&points)
        .done();
    let view = View::new(0.5, (10, 0));
    let maths = Maths::new(f32::sqrt, f32::exp);
    let faces = head.faces(&view, maths);
    assert_eq!(faces.len(), 1);
    assert_eq!(faces[0].rect(), [84.0, 0.0, 64.0, 64.0]);
    assert_eq!(faces[0].points()[0], [116.0, 0.0]);
}

#[test]
fn embeddings_survive_the_database() {
    let v = Embedding::normalised(vec![3.0, 4.0], f32::sqrt);
    assert_eq!(v, [0.6, 0.8]);
    assert_eq!(Embedding::from_blob(&Embedding::to_blob(&v)), v);
    assert!((Embedding::cosine(&v, &v) - 1.0).abs() < 1e-6);
}
