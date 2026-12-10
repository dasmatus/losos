//! The LosOS app's commands. Each is one call into `losos::app::Client`,
//! the API `losos login` and `losos call` are built on, so the app and the
//! terminal client share one sign-in per box. The webview names a box and a
//! path; the token never leaves this side.
//!
//! The losos client is blocking (ureq), so every box command runs on
//! Tauri's blocking pool, never on the main thread.

use std::sync::Arc;

use losos::app::{Answer, Client, Host, Probe, SignIn};
use losos::discover::Found;
use losos::problem::Problem;
use serde::Serialize;
use serde_json::Value;
use tauri::{Manager, State, WebviewWindow};
use tauri_plugin_opener::OpenerExt;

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

fn failure(code: &str, message: impl Into<String>) -> Failure {
    Failure {
        code: code.to_string(),
        message: message.into(),
        help: None,
    }
}

struct Shared(Arc<Client>);

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> losos::problem::Result<T> + Send + 'static,
) -> Result<T, Failure> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| failure("losos::glue", e.to_string()))?
        .map_err(Failure::from)
}

#[tauri::command]
async fn hosts(state: State<'_, Shared>) -> Result<Vec<Host>, Failure> {
    let client = state.0.clone();
    blocking(move || client.hosts()).await
}

/// Boxes announcing themselves on this network that are not saved yet.
/// Only a list: each still goes through probe, the certificate check and
/// LosOS Login.
#[tauri::command]
async fn discover(state: State<'_, Shared>) -> Result<Vec<Found>, Failure> {
    let client = state.0.clone();
    blocking(move || client.discover(3_000)).await
}

#[tauri::command]
async fn probe(state: State<'_, Shared>, url: String) -> Result<Probe, Failure> {
    let client = state.0.clone();
    blocking(move || client.probe(&url)).await
}

#[tauri::command]
async fn begin_sign_in(
    state: State<'_, Shared>,
    url: String,
    accepted: Option<String>,
) -> Result<SignIn, Failure> {
    let client = state.0.clone();
    blocking(move || client.begin_sign_in(&url, accepted.as_deref())).await
}

#[tauri::command]
async fn finish_sign_in(state: State<'_, Shared>, url: String) -> Result<Value, Failure> {
    let client = state.0.clone();
    blocking(move || client.finish_sign_in(&url)).await
}

#[tauri::command]
async fn call(
    state: State<'_, Shared>,
    url: String,
    method: String,
    path: String,
    body: Option<Value>,
) -> Result<Answer, Failure> {
    let client = state.0.clone();
    blocking(move || client.call(&url, &method, &path, body.unwrap_or(Value::Null))).await
}

#[tauri::command]
async fn sign_out(state: State<'_, Shared>, url: String) -> Result<bool, Failure> {
    let client = state.0.clone();
    blocking(move || client.sign_out(&url)).await
}

/// After Connect the window shows the box's own web UI, loaded from the
/// box's real origin; with no session the box shows LosOS Login.
#[tauri::command]
async fn open_web_ui(window: WebviewWindow, url: String) -> Result<(), Failure> {
    let parsed: tauri::Url = url
        .parse()
        .map_err(|_| failure("losos::bad_url", "The box's address is not a URL"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(failure(
            "losos::bad_url",
            "Only a web address can be opened",
        ));
    }
    window
        .navigate(parsed)
        .map_err(|e| failure("losos::navigate", e.to_string()))
}

/// Only an http(s) link opens, in the person's own browser: the LosOS
/// Login approval page the box handed out.
pub fn is_web_link(link: &str) -> bool {
    (link.starts_with("https://") || link.starts_with("http://"))
        && !link.chars().any(|c| c.is_whitespace() || c.is_control())
}

#[tauri::command]
fn open_link(app: tauri::AppHandle, link: String) -> Result<(), Failure> {
    if !is_web_link(&link) {
        return Err(failure("losos::link", "Only a web link can be opened"));
    }
    app.opener()
        .open_url(link, None::<&str>)
        .map_err(|e| failure("losos::link", e.to_string()))
}

/// The native header: the title bar's text on the desktop.
#[tauri::command]
fn set_title(window: WebviewWindow, title: String) -> Result<(), Failure> {
    window
        .set_title(&title)
        .map_err(|e| failure("losos::window", e.to_string()))
}

/// The Liquid Glass level's native half. On macOS the window sits on an
/// NSVisualEffectView (sidebar material) while the level is above 0 and on
/// nothing at 0; the variable part, the blur radius, is Opaline's CSS
/// backdrop blur, since the system material has no radius to set.
/// Elsewhere this is a no-op.
#[tauri::command]
fn set_glass(window: WebviewWindow, level: u8) -> Result<(), Failure> {
    #[cfg(target_os = "macos")]
    {
        use tauri::window::{Effect, EffectState, EffectsBuilder};
        let effects = (level > 0).then(|| {
            EffectsBuilder::new()
                .effect(Effect::Sidebar)
                .state(EffectState::FollowsWindowActiveState)
                .build()
        });
        window
            .set_effects(effects)
            .map_err(|e| failure("losos::window", e.to_string()))?;
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (window, level);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(Shared(Arc::new(Client::real())));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            hosts,
            discover,
            probe,
            begin_sign_in,
            finish_sign_in,
            call,
            sign_out,
            open_web_ui,
            open_link,
            set_title,
            set_glass
        ])
        .run(tauri::generate_context!())
        .expect("the LosOS app could not start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_links_open() {
        assert!(is_web_link("https://box.local/auth/consent?user_code=AB"));
        assert!(is_web_link("http://192.168.1.2/auth"));
        for bad in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "smb://x",
            "https://a b",
            "",
        ] {
            assert!(!is_web_link(bad), "{bad}");
        }
    }

    #[test]
    fn a_problem_reaches_the_webview_whole() {
        let f = Failure::from(Problem::new("losos::path", "no").help("try /api"));
        let v = serde_json::to_value(f).unwrap();
        assert_eq!(v["code"], "losos::path");
        assert_eq!(v["message"], "no");
        assert_eq!(v["help"], "try /api");
    }
}
