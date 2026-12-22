//! The `LosOS` menu in the menu bar of macOS. Elsewhere the page has its
//! actions (`frame`) and the window no bar.

use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::{App, AppHandle, Manager};

use crate::frame::{Action, Frame};
use crate::setup::Setup;

/// The `LosOS` menu.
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
        let submenu = Submenu::with_items(app, "LosOS", true, &[&switch])?;
        if Setup::published() {
            submenu.append(&item("set-up", losos::tr!("tui.app.setUp"), None)?)?;
            submenu.append(&item("terminal", losos::tr!("tui.app.terminal"), None)?)?;
        }
        let menu = Menu::default(app.handle())?;
        // Second: on macOS the first submenu is the application menu.
        menu.insert(&submenu, 1)?;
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
