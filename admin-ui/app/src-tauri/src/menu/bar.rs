//! The menu bar itself. A choice is an action of the app (`frame::Action`)
//! or, where the page does it, goes to the page by its name.

use std::sync::Mutex;

use losos::i18n::t;
use serde::Deserialize;
use serde_json::Value;
use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::{App, AppHandle, Manager, WebviewWindow, Wry};

use super::given::{Given, Open, Page};
use super::parts::{Paged, Parts};
use crate::frame::{Action, Frame};

/// The menus that change with the page.
pub(super) struct Bar {
    menu: Menu<Wry>,
    go: Submenu<Wry>,
    paged: Paged,
    held: Mutex<Held>,
}

#[derive(Default)]
struct Held {
    given: Given,
    /// The menu of the open app, in the bar only while it has actions.
    open: Option<Submenu<Wry>>,
    syncing: bool,
}

impl Bar {
    pub(super) fn add(app: &App) -> tauri::Result<()> {
        let app = app.handle();
        let parts = Parts::new(app);
        let paged = parts.paged()?;
        let go = parts.go()?;
        let menu = Menu::with_items(
            app,
            &[
                &parts.own(&paged)?,
                &parts.file(&paged)?,
                &parts.edit(&paged)?,
                &parts.view(&paged)?,
                &go,
                &parts.window()?,
                &parts.help(&paged)?,
            ],
        )?;
        app.set_menu(menu.clone())?;
        app.on_menu_event(|app, event| Bar::chosen(app, event.id().as_ref()));
        let bar = Bar {
            menu,
            go,
            paged,
            held: Mutex::default(),
        };
        bar.on_the_box(false)?;
        app.manage(bar);
        Ok(())
    }

    /// Whether a page of the box is open for the choices that need one.
    fn on_the_box(&self, there: bool) -> tauri::Result<()> {
        let paged = &self.paged;
        for item in [
            paged.settings(),
            paged.search(),
            paged.sidebar(),
            paged.handbook(),
            paged.folder(),
            paged.sync(),
        ] {
            item.set_enabled(there)?;
        }
        Ok(())
    }

    pub(super) fn fill(window: &WebviewWindow, given: Given) {
        let app = window.app_handle();
        let Some(bar) = app.try_state::<Bar>() else {
            return;
        };
        let Ok(mut held) = bar.held.lock() else {
            return;
        };
        if held.given == given {
            return;
        }
        let shown = bar
            .pages(app, held.given.pages(), given.pages())
            .and_then(|()| bar.open(app, &mut held.open, given.app()))
            .and_then(|()| bar.on_the_box(!given.pages().is_empty()));
        if shown.is_ok() {
            held.given = given;
        }
    }

    /// The sidebar's places, below back and forward and their line.
    fn pages(&self, app: &AppHandle, old: &[Page], new: &[Page]) -> tauri::Result<()> {
        if old == new {
            return Ok(());
        }
        while self.go.items()?.len() > 3 {
            self.go.remove_at(3)?;
        }
        let place = |page: &Page| {
            let id = format!("go:{}", page.to());
            MenuItem::with_id(app, id, page.label(), true, None::<&str>)
        };
        for page in new {
            if page.children().is_empty() {
                self.go.append(&place(page)?)?;
                continue;
            }
            let fold = Submenu::new(app, page.label(), true)?;
            for child in page.children() {
                fold.append(&place(child)?)?;
            }
            self.go.append(&fold)?;
        }
        Ok(())
    }

    /// The open app's menu, after Go.
    fn open(
        &self,
        app: &AppHandle,
        shown: &mut Option<Submenu<Wry>>,
        open: &Open,
    ) -> tauri::Result<()> {
        if let Some(old) = shown.take() {
            self.menu.remove(&old)?;
        }
        if open.name().is_empty() || open.actions().is_empty() {
            return Ok(());
        }
        let own = Submenu::new(app, open.name(), true)?;
        for choice in open.actions() {
            let id = format!("run:{}", choice.id());
            own.append(&MenuItem::with_id(
                app,
                id,
                choice.title(),
                true,
                None::<&str>,
            )?)?;
        }
        self.menu.insert(&own, 5)?;
        *shown = Some(own);
        Ok(())
    }

    pub(super) fn sync(window: &WebviewWindow, said: &Value) {
        let Some(bar) = window.try_state::<Bar>() else {
            return;
        };
        let on = said["on"] == true;
        if let Ok(mut held) = bar.held.lock() {
            held.syncing = on;
        }
        let turn = if on {
            "tui.sync.turnOff"
        } else {
            "tui.sync.turnOn"
        };
        let _ = bar.paged.sync().set_text(t(turn));
    }

    fn chosen(app: &AppHandle, id: &str) {
        // The menu of the icon beside the clock is heard here too.
        if id.starts_with("tray:") {
            return;
        }
        let Some(window) = app.get_webview_window("main") else {
            return;
        };
        let bar = app.state::<Bar>();
        let syncing = bar.held.lock().is_ok_and(|held| held.syncing);
        let named = match id {
            "sync" if syncing => "sync-off",
            "sync" => "sync-on",
            other => other,
        };
        if let Ok(action) = Action::deserialize(&Value::from(named)) {
            let _ = Frame::act(&window, action);
        } else {
            let id = Value::from(id);
            let _ = window.eval(format!("window.__LOSOS_APP__?.chosen({id})"));
        }
    }
}
