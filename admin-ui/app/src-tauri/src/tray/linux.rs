//! The tray icon as `StatusNotifierItem`, which KDE, Waybar and most other
//! bars show, and GNOME with its extension for it.

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, StandardItem};
use ksni::{Icon, MenuItem, OfflineReason, Status, ToolTip};
use losos::sync::Stage;
use tauri::AppHandle;

use super::Tray;
use crate::resident::{Choice, Report, Resident, Row};
use crate::sandbox::Sandbox;

pub(super) struct Shown(Handle<Item>);

/// What the bar asks for.
struct Item {
    app: AppHandle,
    report: Report,
}

impl Shown {
    pub(super) fn new(app: &AppHandle, report: &Report) -> Result<Shown, ksni::Error> {
        let item = Item {
            app: app.clone(),
            report: report.clone(),
        };
        // Until the bar is there, which may start after the app.
        let shown = item
            .assume_sni_available(true)
            // A Flatpak may not own such a name, and needs none.
            .disable_dbus_name(Sandbox::here())
            .spawn()?;
        Resident::seen(app, true);
        Ok(Shown(shown))
    }

    pub(super) fn change(&self, _app: &AppHandle, report: &Report) {
        let report = report.clone();
        self.0.update(|item| item.report = report);
    }

    pub(super) fn end(self, _app: &AppHandle) {
        self.0.shutdown().wait();
    }
}

impl Item {
    fn icon(picture: &tauri::image::Image<'_>) -> Icon {
        let side = |pixels: u32| i32::try_from(pixels).unwrap_or_default();
        let colours = picture.rgba().as_chunks::<4>().0;
        Icon {
            width: side(picture.width()),
            height: side(picture.height()),
            data: colours
                .iter()
                .flat_map(|[red, green, blue, alpha]| [*alpha, *red, *green, *blue])
                .collect(),
        }
    }

    fn row(row: Row) -> MenuItem<Item> {
        let press = |choice: Choice| -> Box<dyn Fn(&mut Item) + Send> {
            Box::new(move |item| Resident::chosen(&item.app, choice.clone()))
        };
        // A bar takes one underscore for the key to press.
        let plain = |said: String| said.replace('_', "__");
        match row {
            Row::Line => MenuItem::Separator,
            Row::Says(said) => MenuItem::from(StandardItem {
                label: plain(said),
                activate: press(Choice::Open),
                ..StandardItem::default()
            }),
            Row::Press(choice, said) => MenuItem::from(StandardItem {
                label: plain(said),
                activate: press(choice),
                ..StandardItem::default()
            }),
            Row::Check(choice, said, checked) => MenuItem::from(CheckmarkItem {
                label: plain(said),
                checked,
                activate: press(choice),
                ..CheckmarkItem::default()
            }),
        }
    }
}

impl ksni::Tray for Item {
    fn id(&self) -> String {
        "us.dasmat.losos.companion".into()
    }

    fn title(&self) -> String {
        "LosOS".into()
    }

    fn status(&self) -> Status {
        if self.report.mood() == Stage::Failed {
            Status::NeedsAttention
        } else {
            Status::Active
        }
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let pictures = Tray::pictures(self.report.mood());
        pictures.iter().map(Item::icon).collect()
    }

    fn attention_icon_pixmap(&self) -> Vec<Icon> {
        self.icon_pixmap()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "LosOS".into(),
            description: self.report.lines().join("\n"),
            icon_name: String::new(),
            icon_pixmap: Vec::new(),
        }
    }

    fn activate(&mut self, _across: i32, _down: i32) {
        Resident::open(&self.app);
    }

    fn menu(&self) -> Vec<MenuItem<Item>> {
        self.report.menu().into_iter().map(Item::row).collect()
    }

    fn watcher_online(&self) {
        Resident::seen(&self.app, true);
    }

    fn watcher_offline(&self, _reason: OfflineReason) -> bool {
        Resident::seen(&self.app, false);
        true
    }
}
