//! The `LosOS` app's commands: find a box (saved, or announced over mDNS),
//! check its certificate with `losos::app::Client` and open the box's own
//! web UI in the window, behind the pinning gate (`guard`). Where there is
//! a `losos` here, the app signs in with `losos auth login` (`setup`).
//! The client blocks, so box commands run on Tauri's blocking pool.

use losos::app::{Client, Host, Probe};
use losos::discover::Found;
use losos::vault::HostKind;
use saved::Saved;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Manager, State, WebviewWindow};

mod agent;
mod approval;
mod bridge;
mod desk;
mod failure;
mod frame;
mod guard;
#[cfg(target_os = "macos")]
mod keychain;
#[cfg(desktop)]
mod lan;
mod launch;
#[cfg(desktop)]
mod login;
mod menu;
mod open;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod pem;
mod place;
#[cfg(desktop)]
mod resident;
mod sandbox;
mod saved;
mod setup;
mod signing;
#[cfg(desktop)]
mod slides;
mod start;
#[cfg(not(target_os = "android"))]
mod stays;
mod sync;
mod terminal;
mod titlebar;
#[cfg(desktop)]
mod tray;
mod window;
mod work;

use failure::Failure;
use open::Open;
use start::Start;
use window::Window;

struct Shared {
    client: Arc<Client>,
    boxes: PathBuf,
}

impl Shared {
    /// The box the app opened last.
    fn last(window: &WebviewWindow) -> Option<String> {
        Saved::last(&window.state::<Shared>().boxes)
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> losos::problem::Result<T> + Send + 'static,
) -> Result<T, Failure> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| Failure::new("losos::glue", e.to_string()))?
        .map_err(Failure::from)
}

#[tauri::command]
async fn hosts(state: State<'_, Shared>) -> Result<Vec<Host>, Failure> {
    let client = state.client.clone();
    let boxes = state.boxes.clone();
    blocking(move || {
        let keychain: Vec<Host> = client
            .hosts()?
            .into_iter()
            .filter(|h| h.kind() == HostKind::Box)
            .collect();
        let taken: Vec<String> = keychain.iter().map(|h| h.url().clone()).collect();
        let mut out: Vec<Host> = saved::load(&boxes)
            .into_iter()
            .filter(|s| !taken.contains(s.url()))
            .map(|s| Host::new(s.url().clone(), HostKind::Box, false, s.pin().clone()))
            .collect();
        out.extend(keychain);
        Ok(out)
    })
    .await
}

/// Boxes announcing themselves on this network that are not saved yet.
/// Only a list: each still goes through probe, certificate and sign-in.
#[tauri::command]
async fn discover(state: State<'_, Shared>) -> Result<Vec<Found>, Failure> {
    let client = state.client.clone();
    let boxes = state.boxes.clone();
    blocking(move || {
        let saved_urls = Saved::urls(&boxes);
        let found = client.discover(3_000)?;
        Ok(found
            .into_iter()
            .filter(|f| !saved_urls.contains(f.url()))
            .collect())
    })
    .await
}

#[tauri::command]
async fn probe(state: State<'_, Shared>, url: String) -> Result<Probe, Failure> {
    let client = state.client.clone();
    let boxes = state.boxes.clone();
    blocking(move || {
        let mut probe = client.probe(&url)?;
        if probe.pinned().is_none() {
            let list = saved::load(&boxes);
            if let Some(pin) = saved::pin_for(&list, probe.url()) {
                probe.set_pinned(Some(pin.to_string()));
                probe.set_changed(
                    probe
                        .certificate()
                        .as_deref()
                        .is_some_and(|c| !losos::app::Pin::same(pin, c)),
                );
            }
        }
        Ok(probe)
    })
    .await
}

/// Check `url`'s certificate, remember it, hold the window to it, and
/// navigate to the box's own web UI; with no session it shows `LosOS` Login.
#[tauri::command]
async fn open_box(
    window: WebviewWindow,
    url: String,
    accepted: Option<String>,
) -> Result<(), Failure> {
    tauri::async_runtime::spawn_blocking(move || Open::enter(&window, &url, accepted.as_deref()))
        .await
        .map_err(|error| Failure::new("losos::glue", error.to_string()))?
}

/// The native header: the title bar's text on the desktop.
#[tauri::command]
fn set_title(window: WebviewWindow, title: &str) -> Result<(), Failure> {
    let set = Window::title(&window, title);
    // Tauri hands the command its own handle; it is done with here.
    drop(window);
    set
}

/// The glass level's native half, on macOS alone.
#[tauri::command]
fn set_glass(window: WebviewWindow, level: u8) -> Result<(), Failure> {
    #[cfg(target_os = "macos")]
    let set = Window::glass(&window, level);
    #[cfg(not(target_os = "macos"))]
    let set = {
        Window::glass(&window, level);
        Ok(())
    };
    drop(window);
    set
}

/// # Panics
/// When Tauri cannot start the app.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    launch::Launch::run(tauri::generate_handler![
        hosts, discover, probe, open_box, set_title, set_glass
    ]);
}
