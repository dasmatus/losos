//! The tray icon of Windows and the menu bar icon of macOS.

use std::sync::Mutex;

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Wry};

use super::Tray;
use crate::resident::{Choice, Report, Resident, Row};

/// A row as the system has it, to change its words in place: a menu that
/// is open would close if it were made anew.
enum Made {
    Item(MenuItem<Wry>),
    Check(CheckMenuItem<Wry>),
    Line(PredefinedMenuItem<Wry>),
}

pub(super) struct Shown {
    icon: TrayIcon<Wry>,
    held: Mutex<(Vec<Row>, Vec<Made>)>,
}

impl Shown {
    pub(super) fn new(app: &AppHandle, report: &Report) -> tauri::Result<Shown> {
        let rows = report.menu();
        let (menu, made) = Shown::menu(app, &rows)?;
        let icon = TrayIconBuilder::with_id("losos")
            .icon_templated(Tray::picture(report.mood()))
            .tooltip(Shown::hint(report))
            .menu(&menu)
            .show_menu_on_left_click(cfg!(target_os = "macos"))
            .on_menu_event(|app, event| Shown::pressed(app, event.id().as_ref()));
        #[cfg(windows)]
        let icon = icon.on_tray_icon_event(|icon, event| {
            use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                Resident::open(icon.app_handle());
            }
        });
        let icon = icon.build(app)?;
        // Windows and macOS always have a place for it.
        Resident::seen(app, true);
        Ok(Shown {
            icon,
            held: Mutex::new((rows, made)),
        })
    }

    pub(super) fn change(&self, app: &AppHandle, report: &Report) {
        let picture = Tray::picture(report.mood());
        let _ = self.icon.set_icon_templated(Some(picture));
        let _ = self.icon.set_tooltip(Some(Shown::hint(report)));
        if let Err(error) = self.fill(app, report.menu()) {
            eprintln!("losos: the tray menu: {error}");
        }
    }

    pub(super) fn end(self, app: &AppHandle) {
        let _ = app.remove_tray_by_id(self.icon.id());
    }

    fn hint(report: &Report) -> String {
        // Windows shows 127 letters of it.
        let said = format!("LosOS\n{}", report.lines().join("\n"));
        said.chars().take(127).collect()
    }

    fn fill(&self, app: &AppHandle, rows: Vec<Row>) -> tauri::Result<()> {
        let Ok(mut held) = self.held.lock() else {
            return Ok(());
        };
        let same = held.0.len() == rows.len()
            && held
                .0
                .iter()
                .zip(&rows)
                .all(|(old, new)| Shown::id(old) == Shown::id(new));
        if !same {
            let (menu, made) = Shown::menu(app, &rows)?;
            self.icon.set_menu(Some(menu))?;
            *held = (rows, made);
            return Ok(());
        }
        for (made, row) in held.1.iter().zip(&rows) {
            match (made, row) {
                (Made::Item(item), Row::Says(said) | Row::Press(_, said)) => item.set_text(said)?,
                (Made::Check(item), Row::Check(_, _, checked)) => item.set_checked(*checked)?,
                _ => {}
            }
        }
        held.0 = rows;
        Ok(())
    }

    fn menu(app: &AppHandle, rows: &[Row]) -> tauri::Result<(Menu<Wry>, Vec<Made>)> {
        let made = rows
            .iter()
            .map(|row| {
                let (id, none) = (Shown::id(row), None::<&str>);
                Ok(match row {
                    Row::Says(said) | Row::Press(_, said) => {
                        Made::Item(MenuItem::with_id(app, id, said, true, none)?)
                    }
                    Row::Check(_, said, on) => {
                        Made::Check(CheckMenuItem::with_id(app, id, said, true, *on, none)?)
                    }
                    Row::Line => Made::Line(PredefinedMenuItem::separator(app)?),
                })
            })
            .collect::<tauri::Result<Vec<Made>>>()?;
        let menu = Menu::new(app)?;
        for one in &made {
            let item: &dyn IsMenuItem<Wry> = match one {
                Made::Item(item) => item,
                Made::Check(item) => item,
                Made::Line(line) => line,
            };
            menu.append(item)?;
        }
        Ok((menu, made))
    }

    /// The name a press comes back by; the menu bar of macOS leaves those
    /// that start with `tray:` alone.
    fn id(row: &Row) -> String {
        let name = match row {
            Row::Says(_) => "says",
            Row::Line => "line",
            Row::Press(choice, _) | Row::Check(choice, _, _) => match choice {
                Choice::Folder(url) => return format!("tray:folder:{url}"),
                Choice::Open => "open",
                Choice::Pause => "pause",
                Choice::Resume => "resume",
                Choice::Stay => "stay",
                Choice::Quit => "quit",
            },
        };
        format!("tray:{name}")
    }

    fn pressed(app: &AppHandle, id: &str) {
        let Some(name) = id.strip_prefix("tray:") else {
            return;
        };
        let choice = match name {
            "says" | "open" => Choice::Open,
            "pause" => Choice::Pause,
            "resume" => Choice::Resume,
            "stay" => Choice::Stay,
            "quit" => Choice::Quit,
            other => match other.strip_prefix("folder:") {
                Some(url) => Choice::Folder(url.to_string()),
                None => return,
            },
        };
        Resident::chosen(app, choice);
    }
}
