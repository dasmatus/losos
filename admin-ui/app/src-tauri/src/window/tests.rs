use super::*;

#[test]
fn the_title_shows_the_code_as_the_page_does() {
    assert_eq!(Window::with_code("TNZMRDPZ"), "LosOS: TNZM-RDPZ");
    assert_eq!(Window::with_code("TNZM-RDPZ"), "LosOS: TNZM-RDPZ");
}
