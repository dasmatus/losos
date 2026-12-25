use super::{Bot, Named};

#[test]
fn an_empty_display_name_falls_back_to_the_name() {
    let shown = |display_name| {
        let name = "eva";
        Named { name, display_name }.shown()
    };
    assert_eq!(shown("  Eva "), "Eva");
    assert_eq!(shown("  "), "eva");
    assert_eq!(Bot::Repos.named().shown(), "LosOS Repos");
}
