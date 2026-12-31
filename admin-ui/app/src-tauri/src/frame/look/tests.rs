use serde::Deserialize;

use super::*;
use crate::frame::Action;

#[test]
fn the_script_carries_its_look() {
    let script = Frame::script(&Titlebar::default());
    assert!(!script.contains("__LOSOS_FRAME__") && !script.contains("__LOSOS_BUTTONS__"));
    assert!(script.contains(r#""name":"close""#));
    let drawings = Titlebar::drawings();
    for name in ["minimize", "maximize", "restore", "close"] {
        assert!(drawings[name]["path"].is_string(), "{name}");
    }
}

#[test]
fn the_page_is_locked_before_anything_else_runs() {
    let script = Frame::script(&Titlebar::default());
    assert!(script.starts_with(include_str!("../../locked.js")));
    // Tauri's own lock keeps libraries from loading.
    assert!(!include_str!("../../../tauri.conf.json").contains("freezePrototype"));
}

#[test]
fn every_button_is_an_action_the_app_knows() {
    let look = Frame::look(&Titlebar::default());
    let shown = ["window", "actions"].map(|list| look[list].as_array().unwrap().clone());
    let sync = ["off", "on", "stop"].map(|name| look["sync"][name].clone());
    for button in shown.concat().into_iter().chain(sync) {
        assert!(Action::deserialize(&button["name"]).is_ok(), "{button}");
    }
    for keys in ["zoom-in", "zoom-out", "zoom-reset"] {
        assert!(Action::deserialize(&json!(keys)).is_ok(), "{keys}");
    }
    assert!(Action::deserialize(&json!("format-disk")).is_err());
}
