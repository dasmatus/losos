//! The words of the app's menu bar on macOS, written as Apple's own menus are.

use super::{Entry, Text};

/// The words of the menu bar.
pub(super) struct MenuBar;

impl MenuBar {
    const fn says(
        key: &'static str,
        en: &'static str,
        sk: &'static str,
        de: &'static str,
    ) -> (&'static str, Entry) {
        (
            key,
            Entry {
                en: Text::One(en),
                sk: Text::One(sk),
                de: Text::One(de),
            },
        )
    }

    pub(super) fn messages() -> impl Iterator<Item = &'static (&'static str, Entry)> {
        MenuBar::app().iter().chain(MenuBar::page())
    }

    /// The app's own menu, File and Edit.
    fn app() -> &'static [(&'static str, Entry)] {
        const {
            &[
                MenuBar::says(
                    "tui.menu.about",
                    "About LosOS",
                    "O aplikácii LosOS",
                    "Über LosOS",
                ),
                MenuBar::says(
                    "tui.menu.settings",
                    "Settings…",
                    "Nastavenia…",
                    "Einstellungen …",
                ),
                MenuBar::says("tui.menu.services", "Services", "Služby", "Dienste"),
                MenuBar::says(
                    "tui.menu.hide",
                    "Hide LosOS",
                    "Skryť LosOS",
                    "LosOS ausblenden",
                ),
                MenuBar::says(
                    "tui.menu.hideOthers",
                    "Hide Others",
                    "Skryť ostatné",
                    "Andere ausblenden",
                ),
                MenuBar::says(
                    "tui.menu.showAll",
                    "Show All",
                    "Zobraziť všetko",
                    "Alle einblenden",
                ),
                MenuBar::says(
                    "tui.menu.quit",
                    "Quit LosOS",
                    "Ukončiť LosOS",
                    "LosOS beenden",
                ),
                MenuBar::says("tui.menu.file", "File", "Súbor", "Ablage"),
                MenuBar::says(
                    "tui.menu.openFolder",
                    "Open Synced Folder",
                    "Otvoriť synchronizovaný priečinok",
                    "Abgeglichenen Ordner öffnen",
                ),
                MenuBar::says(
                    "tui.menu.closeWindow",
                    "Close Window",
                    "Zavrieť okno",
                    "Fenster schließen",
                ),
                MenuBar::says("tui.menu.edit", "Edit", "Upraviť", "Bearbeiten"),
                MenuBar::says("tui.menu.undo", "Undo", "Späť", "Widerrufen"),
                MenuBar::says("tui.menu.redo", "Redo", "Znova", "Wiederholen"),
                MenuBar::says("tui.menu.cut", "Cut", "Vystrihnúť", "Ausschneiden"),
                MenuBar::says("tui.menu.copy", "Copy", "Kopírovať", "Kopieren"),
                MenuBar::says("tui.menu.paste", "Paste", "Vložiť", "Einsetzen"),
                MenuBar::says(
                    "tui.menu.selectAll",
                    "Select All",
                    "Vybrať všetko",
                    "Alles auswählen",
                ),
                MenuBar::says("tui.menu.search", "Search…", "Hľadať…", "Suchen …"),
            ]
        }
    }

    /// View, Go, Window and Help.
    fn page() -> &'static [(&'static str, Entry)] {
        const {
            &[
                MenuBar::says("tui.menu.view", "View", "Zobraziť", "Darstellung"),
                MenuBar::says(
                    "tui.menu.sidebar",
                    "Show or Hide Sidebar",
                    "Zobraziť alebo skryť bočný panel",
                    "Seitenleiste ein- oder ausblenden",
                ),
                MenuBar::says(
                    "tui.menu.reload",
                    "Reload Page",
                    "Znova načítať stránku",
                    "Seite neu laden",
                ),
                MenuBar::says("tui.menu.zoomIn", "Zoom In", "Priblížiť", "Vergrößern"),
                MenuBar::says("tui.menu.zoomOut", "Zoom Out", "Oddialiť", "Verkleinern"),
                MenuBar::says(
                    "tui.menu.actualSize",
                    "Actual Size",
                    "Skutočná veľkosť",
                    "Originalgröße",
                ),
                MenuBar::says(
                    "tui.menu.fullscreen",
                    "Enter or Leave Full Screen",
                    "Zapnúť alebo vypnúť celú obrazovku",
                    "Vollbild ein oder aus",
                ),
                MenuBar::says("tui.menu.go", "Go", "Prejsť", "Gehe zu"),
                MenuBar::says("tui.menu.back", "Back", "Dozadu", "Zurück"),
                MenuBar::says("tui.menu.forward", "Forward", "Dopredu", "Vorwärts"),
                MenuBar::says("tui.menu.window", "Window", "Okno", "Fenster"),
                MenuBar::says("tui.menu.zoom", "Zoom", "Zväčšiť", "Zoomen"),
                MenuBar::says("tui.menu.help", "Help", "Pomocník", "Hilfe"),
                MenuBar::says(
                    "tui.menu.handbook",
                    "LosOS Handbook",
                    "Príručka LosOS",
                    "LosOS-Handbuch",
                ),
            ]
        }
    }
}
