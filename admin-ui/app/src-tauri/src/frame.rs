//! The window's frame, which is in the page: `frame.js` draws the buttons
//! and the app's own actions there, and each press comes back as the one
//! command `act`, which only the app's page and the open box may call.

use serde::Deserialize;
use serde_json::{json, Value};
use tauri::ipc::{CapabilityBuilder, Invoke};
use tauri::{AppHandle, Manager, WebviewWindow, Wry};

use crate::desk::Desk;
use crate::setup::Setup;
use crate::sync::Sync;
use crate::terminal::Terminal;
use crate::titlebar::Titlebar;
use crate::{Failure, Start};

/// What a press in the page does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Action {
    /// A page is up, or the window changed its size: the answer to every
    /// action says whether the window fills the screen now.
    Shown,
    Drag,
    Minimize,
    Maximize,
    Close,
    SwitchBox,
    SetUp,
    Terminal,
    SyncOn,
    SyncOff,
    OpenFolder,
}

/// The frame's look, as `frame.js` reads it.
pub(crate) struct Frame;

impl Frame {
    /// The script every page of the window starts with.
    pub(crate) fn script(bar: &Titlebar) -> String {
        include_str!("frame.js")
            .replace("__LOSOS_BUTTONS__", include_str!("buttons.js"))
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

    /// Answer the page's `act`.
    pub(crate) fn invoked(invoke: Invoke<Wry>) -> bool {
        let named = invoke.message.command() == "act";
        let action = match invoke.message.payload() {
            tauri::ipc::InvokeBody::Json(args) => Action::deserialize(&args["name"]).ok(),
            tauri::ipc::InvokeBody::Raw(_) => None,
        };
        let window = invoke.message.webview_ref().get_webview_window("main");
        let (true, Some(action), Some(window)) = (named, action, window) else {
            return false;
        };
        let answer = move || match Frame::act(&window, action) {
            Ok(()) => invoke
                .resolver
                .resolve(window.is_maximized().unwrap_or_default()),
            Err(refused) => invoke.resolver.reject(refused),
        };
        // Android's page stands still until this returns, and what an action
        // asks of the window waits for the page.
        #[cfg(mobile)]
        std::thread::spawn(answer);
        #[cfg(desktop)]
        answer();
        true
    }

    pub(crate) fn act(window: &WebviewWindow, action: Action) -> Result<(), Failure> {
        match action {
            Action::Shown => {
                Titlebar::tell(window);
                Sync::tell(window);
            }
            Action::SyncOn => Sync::turn(window, true),
            Action::SyncOff => Sync::turn(window, false),
            Action::OpenFolder => Sync::open(window)?,
            Action::SwitchBox => {
                window.state::<Desk>().begin(None);
                Start::open(window.app_handle());
            }
            Action::SetUp => Start::open(window.app_handle()),
            Action::Terminal => {
                let window = window.clone();
                std::thread::spawn(move || Terminal::at(&window));
            }
            #[cfg(desktop)]
            Action::Drag | Action::Minimize | Action::Maximize | Action::Close => {
                return Frame::frame(window, action)
                    .map_err(|error| Failure::new("losos::window", error.to_string()));
            }
            #[cfg(mobile)]
            Action::Drag | Action::Minimize | Action::Maximize | Action::Close => {}
        }
        Ok(())
    }

    #[cfg(desktop)]
    fn frame(window: &WebviewWindow, action: Action) -> tauri::Result<()> {
        match action {
            Action::Drag => window.start_dragging(),
            Action::Minimize => window.minimize(),
            Action::Maximize if window.is_maximized()? => window.unmaximize(),
            Action::Maximize => window.maximize(),
            Action::Close => window.close(),
            _ => Ok(()),
        }
    }

    /// Let the pages of the box at `url`, and no other, call `act`.
    pub(crate) fn admit(app: &AppHandle, url: &str) -> Result<(), Failure> {
        let origin = url
            .parse::<tauri::Url>()
            .map_err(|_| Failure::new("losos::bad_url", "The box's address is not a URL"))?
            .origin()
            .ascii_serialization();
        app.add_capability(
            CapabilityBuilder::new(format!("box-{origin}"))
                .local(false)
                .remote(origin)
                .window("main")
                .permission("losos-bridge:default"),
        )
        .map_err(|error| Failure::new("losos::window", error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(Action::deserialize(&json!("format-disk")).is_err());
    }
}
