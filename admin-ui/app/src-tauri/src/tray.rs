//! The icon in the system tray. Linux has it over
//! D-Bus (`linux`), Windows and macOS through Tauri (`system`).

#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(target_os = "linux"))]
mod system;

use losos::sync::Stage;
use tauri::image::Image;
use tauri::AppHandle;

#[cfg(target_os = "linux")]
use linux::Shown;
#[cfg(not(target_os = "linux"))]
use system::Shown;

use crate::resident::Report;

/// The icon, for as long as the app runs.
pub(crate) struct Tray(Shown);

impl Tray {
    /// Show `report` in `tray`, where the icon is added the first time.
    pub(crate) fn show(app: &AppHandle, tray: &mut Option<Tray>, report: &Report) {
        if let Some(Tray(shown)) = tray {
            return shown.change(app, report);
        }
        match Shown::new(app, report) {
            Ok(shown) => *tray = Some(Tray(shown)),
            Err(error) => eprintln!("losos: no tray icon: {error}"),
        }
    }

    /// The pictures of `mood`, a smaller and a larger one.
    #[cfg(not(target_os = "macos"))]
    fn pictures(mood: Stage) -> [Image<'static>; 2] {
        match mood {
            Stage::Synced => [
                tauri::include_image!("icons/tray/synced-24.png"),
                tauri::include_image!("icons/tray/synced-48.png"),
            ],
            Stage::Paused => [
                tauri::include_image!("icons/tray/paused-24.png"),
                tauri::include_image!("icons/tray/paused-48.png"),
            ],
            Stage::Failed => [
                tauri::include_image!("icons/tray/failed-24.png"),
                tauri::include_image!("icons/tray/failed-48.png"),
            ],
            Stage::Syncing => [
                tauri::include_image!("icons/tray/syncing-24.png"),
                tauri::include_image!("icons/tray/syncing-48.png"),
            ],
            Stage::Off => [
                tauri::include_image!("icons/tray/plain-24.png"),
                tauri::include_image!("icons/tray/plain-48.png"),
            ],
        }
    }

    /// The picture of `mood` in one colour, which the menu bar gives it.
    #[cfg(target_os = "macos")]
    fn picture(mood: Stage) -> Image<'static> {
        match mood {
            Stage::Synced => tauri::include_image!("icons/tray/synced-mac.png"),
            Stage::Paused => tauri::include_image!("icons/tray/paused-mac.png"),
            Stage::Failed => tauri::include_image!("icons/tray/failed-mac.png"),
            Stage::Syncing => tauri::include_image!("icons/tray/syncing-mac.png"),
            Stage::Off => tauri::include_image!("icons/tray/plain-mac.png"),
        }
    }

    #[cfg(windows)]
    fn picture(mood: Stage) -> Image<'static> {
        let [_, large] = Tray::pictures(mood);
        large
    }
}
