//! The `LosOS` app's commands: find a box (saved, or announced over mDNS),
//! check its certificate with `losos::app::Client` and open the box's own
//! web UI in the window, where `LosOS` Login signs in. The app keeps no
//! tokens; the session is the web view's.
//!
//! The losos client is blocking (ureq), so every box command runs on
//! Tauri's blocking pool, never on the main thread.

use std::path::PathBuf;
use std::sync::Arc;

use losos::app::{Client, Host, Probe};
use losos::discover::Found;
use losos::problem::Problem;
use losos::vault::HostKind;
use serde::Serialize;
use tauri::{Manager, State, WebviewWindow};

mod saved;
mod window;

use window::Window;

/// A refusal, as the webview sees it (src/native/glue.ts `Problem`).
#[derive(Debug, Serialize)]
pub struct Failure {
    code: String,
    message: String,
    help: Option<String>,
}

impl From<Problem> for Failure {
    fn from(p: Problem) -> Failure {
        Failure {
            code: p.code.to_string(),
            message: p.message,
            help: p.help,
        }
    }
}

impl Failure {
    fn new(code: &str, message: impl Into<String>) -> Failure {
        Failure {
            code: code.to_string(),
            message: message.into(),
            help: None,
        }
    }
}

struct Shared {
    client: Arc<Client>,
    boxes: PathBuf,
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
            .filter(|h| h.kind == HostKind::Box)
            .collect();
        let taken: Vec<String> = keychain.iter().map(|h| h.url.clone()).collect();
        let mut out: Vec<Host> = saved::load(&boxes)
            .into_iter()
            .filter(|s| !taken.contains(&s.url))
            .map(|s| Host {
                url: s.url,
                kind: HostKind::Box,
                signed_in: false,
                pinned: s.pin,
            })
            .collect();
        out.extend(keychain);
        Ok(out)
    })
    .await
}

/// Boxes announcing themselves on this network that are not saved yet.
/// Only a list: each still goes through probe, the certificate check and
/// `LosOS` Login.
#[tauri::command]
async fn discover(state: State<'_, Shared>) -> Result<Vec<Found>, Failure> {
    let client = state.client.clone();
    let boxes = state.boxes.clone();
    blocking(move || {
        let saved_urls: Vec<String> = saved::load(&boxes).into_iter().map(|s| s.url).collect();
        let found = client.discover(3_000)?;
        Ok(found
            .into_iter()
            .filter(|f| !saved_urls.contains(&f.url))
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
        if probe.pinned.is_none() {
            let list = saved::load(&boxes);
            if let Some(pin) = saved::pin_for(&list, &probe.url) {
                probe.pinned = Some(pin.to_string());
                probe.changed = probe
                    .certificate
                    .as_deref()
                    .is_some_and(|c| !losos::app::Pin::same(pin, c));
            }
        }
        Ok(probe)
    })
    .await
}

/// Check `url`'s certificate, remember it, and navigate the window to
/// the box's own web UI; with no session the box shows `LosOS` Login.
#[tauri::command]
async fn open_box(
    window: WebviewWindow,
    state: State<'_, Shared>,
    url: String,
    accepted: Option<String>,
) -> Result<(), Failure> {
    let client = state.client.clone();
    let boxes = state.boxes.clone();

    let probe = tauri::async_runtime::spawn_blocking(move || -> Result<Probe, Failure> {
        let list = saved::load(&boxes);
        let saved_pin = saved::pin_for(&list, &url);
        let probe = client.check(&url, accepted.as_deref().or(saved_pin))?;
        if let (Some(saved), Some(cert)) = (
            saved::pin_for(&list, &probe.url),
            probe.certificate.as_deref(),
        ) {
            if !losos::app::Pin::same(saved, cert) {
                return Err(Failure::from(Problem::new(
                    "losos::certificate_changed",
                    losos::tr!("tui.login.certChanged2", url = &probe.url),
                )));
            }
        }
        saved::remember(&boxes, &probe.url, probe.certificate.clone())
            .map_err(|e| Failure::new("losos::saved", e.to_string()))?;
        Ok(probe)
    })
    .await
    .map_err(|e| Failure::new("losos::glue", e.to_string()))??;

    // Elsewhere the window relies on the system trusting the box's
    // certificate, which the first-run wizard installs.
    #[cfg(target_os = "linux")]
    Window::trust(&window, &probe)?;

    let parsed: tauri::Url = probe
        .url
        .parse()
        .map_err(|_| Failure::new("losos::bad_url", "The box's address is not a URL"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(Failure::new(
            "losos::bad_url",
            "Only a web address can be opened",
        ));
    }
    window
        .navigate(parsed)
        .map_err(|e| Failure::new("losos::navigate", e.to_string()))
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

/// The window's page when it started, for Switch box.
#[cfg(desktop)]
struct Start(tauri::Url);

/// # Panics
/// When Tauri cannot start the app or the window named `main` is missing.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let boxes = app.path().app_data_dir()?.join("boxes.json");
            app.manage(Shared {
                client: Arc::new(Client::real()),
                boxes,
            });

            losos::i18n::set_locale(losos::i18n::Locale::detect(None, |name| {
                std::env::var(name).ok()
            }));

            #[cfg(desktop)]
            {
                let switch = tauri::menu::MenuItem::with_id(
                    app,
                    "switch-box",
                    losos::tr!("tui.app.switchBox"),
                    true,
                    Some("CmdOrCtrl+Shift+O"),
                )?;
                let submenu = tauri::menu::Submenu::with_items(app, "LosOS", true, &[&switch])?;
                let menu = tauri::menu::Menu::default(app.handle())?;
                // Second: on macOS the first submenu is the application menu.
                menu.insert(&submenu, 1)?;
                app.set_menu(menu)?;

                let start = app.get_webview_window("main").unwrap().url()?;
                app.manage(Start(start));
                app.on_menu_event(|app, event| {
                    if event.id() == "switch-box" {
                        if let Some(window) = app.get_webview_window("main") {
                            let start = app.state::<Start>();
                            let _ = window.navigate(start.0.clone());
                        }
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            hosts, discover, probe, open_box, set_title, set_glass
        ])
        .run(tauri::generate_context!())
        .expect("the LosOS app could not start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_problem_reaches_the_webview_whole() {
        let f = Failure::from(Problem::new("losos::path", "no").help("try /api"));
        let v = serde_json::to_value(f).unwrap();
        assert_eq!(v["code"], "losos::path");
        assert_eq!(v["message"], "no");
        assert_eq!(v["help"], "try /api");
    }
}
