//! What `frame.js` starts with: the script, its words and its drawings.

use serde_json::{json, Value};

use super::Frame;
use crate::setup::Setup;
use crate::titlebar::Titlebar;

impl Frame {
    /// The script every page of the window starts with.
    pub(crate) fn script(bar: &Titlebar) -> String {
        include_str!("../frame.js")
            .replace("__LOSOS_BUTTONS__", include_str!("../buttons.js"))
            .replace("__LOSOS_FRAME__", &Frame::look(bar).to_string())
    }

    fn look(bar: &Titlebar) -> Value {
        let button = |name: &str, label: String, path: &str| json!({ "name": name, "label": label, "path": path });
        let mut actions = Vec::new();
        if Setup::published() {
            actions.push(button(
                "set-up",
                losos::tr!("tui.app.setUp"),
                "M2.5 3.5h11v7h-11zM6 13.5h4M8 10.5v3",
            ));
            actions.push(button(
                "terminal",
                losos::tr!("tui.app.terminal"),
                "M2.5 3h11v10h-11zM5 6l2 2-2 2M8.5 10H11",
            ));
        }
        actions.push(button(
            "switch-box",
            losos::tr!("tui.app.switchBox"),
            "M3 5.5h9.5M10 3l2.5 2.5L10 8M13 10.5H3.5M6 8l-2.5 2.5L6 13",
        ));
        json!({
            "bar": bar.look(),
            "setUp": Setup::published(),
            // Its actions are in the menu bar, and the page's go there too.
            "menus": cfg!(target_os = "macos"),
            // Whether the page measures the system's text size.
            "measures": cfg!(target_os = "ios"),
            // As tall as the space the web UI keeps: styles/app-window.css.
            "grip": 40,
            "actions": actions,
            "look": if cfg!(windows) { "windows" } else { "gnome" },
            "window": [
                { "name": "minimize", "label": losos::tr!("tui.app.minimize") },
                { "name": "maximize", "label": losos::tr!("tui.app.maximize") },
                { "name": "close", "label": losos::tr!("tui.app.close") },
            ],
            "drawings": Titlebar::drawings(),
            "sync": {
                "off": button("sync-on", losos::tr!("tui.sync.turnOn"), "M3 8a5 5 0 0 1 9-3M13 8a5 5 0 0 1-9 3M12 2v3H9M4 14v-3h3"),
                "on": button("open-folder", String::new(), "M2 4h4l1.5 1.5H14v7H2z"),
                "stop": button("sync-off", losos::tr!("tui.sync.turnOff"), "M4 4l8 8M12 4l-8 8"),
            },
        })
    }
}

#[cfg(test)]
mod tests {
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
}
