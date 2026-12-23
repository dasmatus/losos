//! Keeping the person's `LosOS` Cloud files on this device, and saying how
//! that goes in the web UI. Where there is a `losos` for this computer it
//! does the syncing, started with every session; elsewhere the app does.

use std::path::PathBuf;
use std::time::Duration;

use losos::app::{Syncing, Window};
use losos::keychain::own::Own;
use losos::problem::Problem;
use losos::sync::{Folder, Stage, Status};
use serde_json::json;
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::approval::Session;
use crate::desk::{Desk, Place};
use crate::menu::Menus;
use crate::setup::Setup;
use crate::terminal::Terminal;
use crate::Failure;
#[cfg(mobile)]
use crate::{saved, Shared};

#[cfg(desktop)]
mod computer;
#[cfg(mobile)]
mod phone;
#[cfg(desktop)]
pub use computer::Alone;

pub(crate) struct Sync;

impl Sync {
    /// Follow the folder of whichever box is open, and on a phone go on with
    /// what was synced when the app was last open.
    pub(crate) fn start(window: &WebviewWindow) {
        #[cfg(mobile)]
        for kept in saved::load(&window.state::<Shared>().boxes) {
            if let Ok(syncing) = Sync::with(window.app_handle(), &kept.url) {
                if syncing.folder.wanted() {
                    Sync::keep_going(window, &syncing);
                }
            }
        }
        let window = window.clone();
        std::thread::spawn(move || {
            let mut last = Status::default();
            loop {
                std::thread::sleep(Duration::from_secs(1));
                let now = Sync::status(&window).unwrap_or_default();
                if now != last {
                    last = now;
                    Sync::tell(&window);
                }
            }
        });
    }

    /// The app's own syncing with the box at `url`.
    fn with(app: &AppHandle, url: &str) -> losos::problem::Result<Syncing> {
        let lost = |error: tauri::Error| Problem::new("losos::sync::folder", error.to_string());
        let private = app.path().app_data_dir().map_err(lost)?;
        #[cfg(desktop)]
        let folder = Folder::of(url, &std::env::vars().collect(), None)?;
        #[cfg(mobile)]
        let folder = {
            let usual = Sync::usual(app).map_err(lost)?;
            Folder::within(&private.join("sync"), url, None, &usual)?
        };
        Ok(Syncing {
            url: url.to_string(),
            folder,
            keychain: Own::keychain(&private),
        })
    }

    fn here(window: &WebviewWindow) -> Option<(Place, Syncing)> {
        let (place, _) = window.state::<Desk>().place()?;
        let syncing = Sync::with(window.app_handle(), &place.url).ok()?;
        Some((place, syncing))
    }

    fn status(window: &WebviewWindow) -> Option<Status> {
        Some(Sync::here(window)?.1.folder.status())
    }

    /// Put the state into the page, when it is one of the open box.
    pub(crate) fn tell(window: &WebviewWindow) {
        let Some((place, syncing)) = Sync::here(window) else {
            return;
        };
        let at = window.url().map(|url| url.origin());
        let own = place.url.parse::<tauri::Url>().map(|url| url.origin());
        if !matches!((at, own), (Ok(at), Ok(own)) if at == own) {
            return;
        }
        let status = syncing.folder.status();
        let said = Sync::said(&status, syncing.folder.wanted());
        let _ = window.eval(format!("window.__LOSOS_APP__?.sync({said})"));
        Menus::sync(window, &said);
    }

    /// What the page is told: whether syncing is on, its state and its line.
    fn said(status: &Status, on: bool) -> serde_json::Value {
        let why = status.detail.iter().chain(&status.skipped);
        json!({
            "on": on,
            "state": if on && status.stage == Stage::Off { Stage::Syncing } else { status.stage },
            "label": if on { status.line() } else { losos::tr!("tui.sync.turnOn") },
            "detail": why.map(String::as_str).collect::<Vec<_>>().join("\n"),
        })
    }

    /// Start or stop syncing with the open box.
    pub(crate) fn turn(window: &WebviewWindow, on: bool) {
        let window = window.clone();
        std::thread::spawn(move || {
            let turned = if Setup::published() {
                let switch = if on { "on" } else { "off" };
                Setup::work(&window).and_then(|work| {
                    let url = work.place.url.clone();
                    work.drive(&["sync", "background", switch, "--host", &url])
                })
            } else {
                Sync::by_itself(&window, on).map(|()| Vec::new())
            };
            if let Err(refused) = turned {
                Terminal::missing(&window, refused);
            }
            Sync::tell(&window);
        });
    }

    /// The same without a `losos`: the session in the window makes the app
    /// password, so nobody is asked again.
    fn by_itself(window: &WebviewWindow, on: bool) -> Result<(), Failure> {
        let nowhere = || Failure::new("losos::app::nowhere", "No box is open");
        let (place, syncing) = Sync::here(window).ok_or_else(nowhere)?;
        if !on {
            syncing.folder.want(false)?;
            return Sync::rest(window, &syncing);
        }
        let session = Session::of(window, &place.url)
            .ok_or_else(|| Failure::new("losos::app::session", "Sign in to the box first"))?;
        let signed_in = Window {
            url: &place.url,
            pin: place.pin.as_deref(),
            session: &session,
        };
        syncing.ask(&signed_in, &Sync::device())?;
        Sync::keep_going(window, &syncing);
        Ok(())
    }

    /// Show the folder in the system's own file manager.
    pub(crate) fn open(window: &WebviewWindow) -> Result<(), Failure> {
        let folder: Option<PathBuf> = Sync::here(window).map(|(_, own)| own.folder.at);
        folder.map_or(Ok(()), |at| Sync::show(window, &at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_told_what_to_show() {
        let off = Sync::said(&Status::default(), false);
        assert_eq!((&off["on"], &off["state"]), (&json!(false), &json!("off")));
        assert_eq!(off["label"], losos::tr!("tui.sync.turnOn"));
        // Wanted, and nothing has looked yet.
        assert_eq!(Sync::said(&Status::default(), true)["state"], "syncing");
        let failed = Status {
            stage: Stage::Failed,
            detail: Some("The box is off".into()),
            ..Status::default()
        };
        let said = Sync::said(&failed, true);
        assert_eq!(
            (&said["state"], &said["detail"]),
            (&json!("failed"), &json!("The box is off"))
        );
    }
}
