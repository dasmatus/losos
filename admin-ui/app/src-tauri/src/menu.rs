//! The app's entries in its own menu, in the menu bar of macOS. Elsewhere the page has its
//! actions (`frame`) and the window no bar.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::{App, AppHandle, Manager};

use crate::frame::{Action, Frame};
use crate::setup::Setup;

/// Those entries.
pub(crate) struct Items;

impl Items {
    pub(crate) fn add(app: &App) -> tauri::Result<()> {
        let item = |id: &str, text: String, keys: Option<&str>| {
            MenuItem::with_id(app, id, text, true, keys)
        };
        let switch = item(
            "switch-box",
            losos::tr!("tui.app.switchBox"),
            Some("CmdOrCtrl+Shift+O"),
        )?;
        let menu = Menu::default(app.handle())?;
        // The first menu of the bar has the app's name and is the app's own.
        let bar = menu.items()?;
        if let Some(own) = bar.first().and_then(|first| first.as_submenu()) {
            // Below About and its line.
            own.insert(&PredefinedMenuItem::separator(app)?, 2)?;
            if Setup::published() {
                own.insert(&item("terminal", losos::tr!("tui.app.terminal"), None)?, 2)?;
                own.insert(&item("set-up", losos::tr!("tui.app.setUp"), None)?, 2)?;
            }
            own.insert(&switch, 2)?;
        }
        app.set_menu(menu)?;
        app.on_menu_event(|app, event| Items::chosen(app, event.id().as_ref()));
        Ok(())
    }

    fn chosen(app: &AppHandle, id: &str) {
        let action = match id {
            "switch-box" => Action::SwitchBox,
            "set-up" => Action::SetUp,
            "terminal" => Action::Terminal,
            _ => return,
        };
        if let Some(window) = app.get_webview_window("main") {
            let _ = Frame::act(&window, action);
        }
    }
}
