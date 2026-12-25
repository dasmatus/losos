use super::*;

#[test]
fn the_mode_comes_from_the_flag_then_colorfgbg() {
    let env = |v: &'static str| move |n: &str| (n == "COLORFGBG").then(|| v.to_string());
    assert_eq!(
        Detect::detect_mode(Some("light"), &env("15;0")),
        Mode::Light
    );
    assert_eq!(Detect::detect_mode(None, &env("0;15")), Mode::Light);
    assert_eq!(Detect::detect_mode(None, &env("15;0")), Mode::Dark);
    assert_eq!(Detect::detect_mode(None, &|_| None), Mode::Dark);
}

#[test]
fn the_logo_is_a_fish_and_not_a_blank() {
    let small = logo_cells(LogoSize::Small, (0, 0, 0));
    assert_eq!(small[0].len(), 16);
    let inked = small.iter().flatten().filter(|c| c.ch != ' ').count();
    assert!(inked > 20, "{inked} cells");
    assert_eq!(logo_cells(LogoSize::Large, (0, 0, 0))[0].len(), 34);
}

#[test]
fn nearest_256() {
    assert_eq!(nearest256(0, 0, 0), 16);
    assert_eq!(nearest256(255, 255, 255), 231);
    assert_eq!(nearest256(128, 128, 128), 244);
}
