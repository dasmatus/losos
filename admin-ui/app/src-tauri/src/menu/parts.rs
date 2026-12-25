//! What the menus are made of, titled in the person's language.

use losos::i18n::t;
use tauri::menu::{
    AboutMetadata, IsMenuItem, MenuItem, PredefinedMenuItem as Own, Submenu, HELP_SUBMENU_ID,
    WINDOW_SUBMENU_ID,
};
use tauri::{AppHandle, Wry};

use crate::setup::Setup;

type Made<Part> = tauri::Result<Part>;

/// Makes the parts for one app.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Parts<'a> {
    app: &'a AppHandle,
}

/// The choices that need a page of the box, greyed out without one.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(super) struct Paged {
    settings: MenuItem<Wry>,
    search: MenuItem<Wry>,
    sidebar: MenuItem<Wry>,
    handbook: MenuItem<Wry>,
    folder: MenuItem<Wry>,
    sync: MenuItem<Wry>,
}

impl Parts<'_> {
    /// A choice the app or the page answers by `id`; `keys` may be empty.
    fn item(&self, id: &str, title: &str, keys: &str) -> Made<MenuItem<Wry>> {
        MenuItem::with_id(
            self.app,
            id,
            t(title),
            true,
            Some(keys).filter(|k| !k.is_empty()),
        )
    }

    fn line(&self) -> Made<Own<Wry>> {
        Own::separator(self.app)
    }

    fn menu(&self, title: &str, items: &[&dyn IsMenuItem<Wry>]) -> Made<Submenu<Wry>> {
        Submenu::with_items(self.app, t(title), true, items)
    }

    pub(super) fn paged(&self) -> Made<Paged> {
        let paged = Paged {
            settings: self.item("go:/settings", "tui.menu.settings", "Cmd+,")?,
            search: self.item("search", "tui.menu.search", "Cmd+K")?,
            sidebar: self.item("sidebar", "tui.menu.sidebar", "Ctrl+Cmd+S")?,
            handbook: self.item("go:/handbook/", "tui.menu.handbook", "")?,
            folder: self.item("open-folder", "tui.menu.openFolder", "")?,
            sync: self.item("sync", "tui.sync.turnOn", "")?,
        };
        Ok(paged)
    }

    /// The app's own menu, the first of the bar.
    pub(super) fn own(&self, paged: &Paged) -> Made<Submenu<Wry>> {
        let app = self.app;
        let about = AboutMetadata {
            name: Some("LosOS".into()),
            version: Some(app.package_info().version.to_string()),
            ..AboutMetadata::default()
        };
        let own = Submenu::with_items(
            app,
            "LosOS",
            true,
            &[
                &Own::about(app, Some(&t("tui.menu.about")), Some(about))?,
                &self.line()?,
                &paged.settings,
                &self.line()?,
            ],
        )?;
        if Setup::published() {
            own.append(&self.item("set-up", "tui.app.setUp", "")?)?;
            own.append(&self.item("terminal", "tui.app.terminal", "")?)?;
        }
        own.append_items(&[
            &self.item("switch-box", "tui.app.switchBox", "Cmd+Shift+O")?,
            &self.line()?,
            &Own::services(app, Some(&t("tui.menu.services")))?,
            &self.line()?,
            &Own::hide(app, Some(&t("tui.menu.hide")))?,
            &Own::hide_others(app, Some(&t("tui.menu.hideOthers")))?,
            &Own::show_all(app, Some(&t("tui.menu.showAll")))?,
            &self.line()?,
            &Own::quit(app, Some(&t("tui.menu.quit")))?,
        ])?;
        Ok(own)
    }

    pub(super) fn file(&self, paged: &Paged) -> Made<Submenu<Wry>> {
        let close = Own::close_window(self.app, Some(&t("tui.menu.closeWindow")))?;
        let items: [&dyn IsMenuItem<Wry>; 4] = [&paged.folder, &paged.sync, &self.line()?, &close];
        self.menu("tui.menu.file", &items)
    }

    pub(super) fn edit(&self, paged: &Paged) -> Made<Submenu<Wry>> {
        let app = self.app;
        self.menu(
            "tui.menu.edit",
            &[
                &Own::undo(app, Some(&t("tui.menu.undo")))?,
                &Own::redo(app, Some(&t("tui.menu.redo")))?,
                &self.line()?,
                &Own::cut(app, Some(&t("tui.menu.cut")))?,
                &Own::copy(app, Some(&t("tui.menu.copy")))?,
                &Own::paste(app, Some(&t("tui.menu.paste")))?,
                &Own::select_all(app, Some(&t("tui.menu.selectAll")))?,
                &self.line()?,
                &paged.search,
            ],
        )
    }

    pub(super) fn view(&self, paged: &Paged) -> Made<Submenu<Wry>> {
        self.menu(
            "tui.menu.view",
            &[
                &paged.sidebar,
                &self.item("reload", "tui.menu.reload", "Cmd+R")?,
                &self.line()?,
                &self.item("zoom-reset", "tui.menu.actualSize", "Cmd+0")?,
                &self.item("zoom-in", "tui.menu.zoomIn", "Cmd+=")?,
                &self.item("zoom-out", "tui.menu.zoomOut", "Cmd+-")?,
                &self.line()?,
                &Own::fullscreen(self.app, Some(&t("tui.menu.fullscreen")))?,
            ],
        )
    }

    pub(super) fn go(&self) -> Made<Submenu<Wry>> {
        self.menu(
            "tui.menu.go",
            &[
                &self.item("back", "tui.menu.back", "Cmd+[")?,
                &self.item("forward", "tui.menu.forward", "Cmd+]")?,
                &self.line()?,
            ],
        )
    }

    pub(super) fn window(&self) -> Made<Submenu<Wry>> {
        let minimize = Own::minimize(self.app, Some(&t("tui.app.minimize")))?;
        let zoom = Own::maximize(self.app, Some(&t("tui.menu.zoom")))?;
        let items: [&dyn IsMenuItem<Wry>; 2] = [&minimize, &zoom];
        Submenu::with_id_and_items(
            self.app,
            WINDOW_SUBMENU_ID,
            t("tui.menu.window"),
            true,
            &items,
        )
    }

    pub(super) fn help(&self, paged: &Paged) -> Made<Submenu<Wry>> {
        let items: [&dyn IsMenuItem<Wry>; 1] = [&paged.handbook];
        Submenu::with_id_and_items(self.app, HELP_SUBMENU_ID, t("tui.menu.help"), true, &items)
    }
}
