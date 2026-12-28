use super::*;

#[test]
fn a_size_is_rounded_up_to_one_that_is_drawn() {
    let sizes = [1, 64, 65, 512, 1000, 5000].map(Preview::size_for);
    assert_eq!(sizes, [64, 64, 256, 512, 1024, 1024]);
}

#[test]
fn a_kept_picture_knows_its_content() {
    let preview = Preview {
        etag: "e-2.x",
        size: 256,
    };
    assert_eq!(preview.tag(), "\"pe-2.x-256\"");
    assert_eq!(preview.file_name(true), "256-e-2.x.png");
    assert!(Preview::is_current(&preview.file_name(false), "e-2.x"));
    assert!(!Preview::is_current("256-e1.jpg", "e2"));
    assert!(!Preview::is_current("odd", "odd"));
}

#[test]
fn a_huge_picture_is_not_decoded() {
    assert!(!PictureLimit::too_many_pixels(8000, 10_000));
    assert!(PictureLimit::too_many_pixels(u32::MAX, u32::MAX));
    assert!(Preview::can_draw("image/webp"));
    assert!(!Preview::can_draw("image/svg+xml"));
}
