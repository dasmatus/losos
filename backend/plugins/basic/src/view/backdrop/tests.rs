use super::*;
use serde_json::json;

#[test]
fn a_gif_plays_unless_less_motion_is_asked_for() {
    let look = |kind: &str| {
        json!({"veil": 60, "background": {
            "kind": "upload", "contentType": kind, "url": "/api/look/background/ada?v=2",
        }})
    };
    let gif = Backdrop::of(&look("image/gif")).unwrap();
    assert!(gif.sheet().ends_with("&veil=60&moving=1"));
    assert!(gif
        .css()
        .starts_with("@media (prefers-reduced-motion: no-preference) { :root"));
    let png = Backdrop::of(&look("image/png")).unwrap();
    assert!(png.sheet().ends_with("&veil=60"));
    assert!(png.css().starts_with(":root"));
}
