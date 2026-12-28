use super::*;

#[test]
fn a_picture_shrinks_and_keeps_its_aspect() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("a.png");
    let img = image::RgbImage::from_fn(400, 200, |x, _| image::Rgb([(x % 255) as u8, 0, 0]));
    img.save(&src).unwrap();
    let (bytes, png) = render(&src, 64).unwrap();
    assert!(!png);
    let back = image::load_from_memory(&bytes).unwrap();
    assert_eq!((back.width(), back.height()), (64, 32));
    assert_eq!(Preview::size_for(100), 256);
    assert_eq!(Preview::size_for(5000), 1024);
}

#[test]
fn a_new_size_keeps_the_other_sizes_of_the_same_content() {
    let d = tempfile::tempdir().unwrap();
    for name in ["64-e2.jpg", "256-e2.png", "1024-e1.jpg", "64-e1.jpg"] {
        std::fs::write(d.path().join(name), b"x").unwrap();
    }
    forget_older(d.path(), "e2");
    let mut left: Vec<String> = std::fs::read_dir(d.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left, ["256-e2.png", "64-e2.jpg"]);
}

#[test]
fn transparency_stays_png() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("a.png");
    image::RgbaImage::new(10, 10).save(&src).unwrap();
    assert!(render(&src, 64).unwrap().1);
}

#[test]
fn a_broken_file_is_an_error_not_a_panic() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("a.jpg");
    std::fs::write(&src, b"not a jpeg at all").unwrap();
    assert!(render(&src, 64).is_err());
}
