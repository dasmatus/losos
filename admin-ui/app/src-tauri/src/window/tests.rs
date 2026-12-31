use super::*;

#[test]
fn the_title_shows_the_code_as_the_page_does() {
    assert_eq!(Window::with_code("TNZMRDPZ"), "LosOS: TNZM-RDPZ");
    assert_eq!(Window::with_code("TNZM-RDPZ"), "LosOS: TNZM-RDPZ");
}

#[test]
fn a_tile_of_any_size_is_filled_on_linux() {
    let config = WindowConfig {
        min_width: Some(320.0),
        min_height: Some(320.0),
        ..WindowConfig::default()
    };
    let window = Window::tiled(&config);
    let least = (!cfg!(target_os = "linux")).then_some(320.0);
    assert_eq!((window.min_width, window.min_height), (least, least));
}

#[test]
fn a_quarter_of_a_small_laptop_s_screen_holds_the_window() {
    let conf: serde_json::Value =
        serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    let least = conf["app"]["windows"][0]["minHeight"].as_f64();
    assert!(least.is_some_and(|height| height <= 768.0 / 2.0));
}
