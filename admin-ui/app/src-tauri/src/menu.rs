//! The `LosOS` menu on the desktop.

use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::{App, AppHandle, Manager};

use crate::desk::Desk;
use crate::setup::Setup;
use crate::terminal::Terminal;
use crate::Start;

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
        match id {
            "switch-box" => {
                app.state::<Desk>().begin(None);
                Start::open(app);
            }
            "set-up" => Start::open(app),
            "terminal" => {
                let app = app.clone();
                std::thread::spawn(move || Items::terminal(&app));
            }
            _ => {}
        }
    }

    /// The terminal client at the open box; without one, or without
    /// `losos` or a terminal, the native page says what is missing.
    fn terminal(app: &AppHandle) {
        let Some(window) = app.get_webview_window("main") else {
            return;
        };
        let opened = Setup::work(&window)
            .and_then(|work| Terminal::open(work.program.path(), &work.place.url));
        if let Err(refused) = opened {
            let desk = app.state::<Desk>();
            if let Some((_, visit)) = desk.place() {
                desk.change(visit, |view| view.problem = Some(refused));
            }
            Start::open(app);
        }
    }
}
