//! Syncing on a phone: in the app itself. Android keeps it going with the
//! service of `mobile/android`, iOS wakes it as `mobile/ios` asks.

use std::path::{Path, PathBuf};

use losos::app::{Phone, Syncing};
#[cfg(target_os = "ios")]
use serde_json::Value;
use tauri::{AppHandle, Manager, WebviewWindow};

use super::Sync;
use crate::{saved, Failure, Shared};

impl Sync {
    /// Where the files are: on iOS the app's folder in Files, on Android
    /// the one `Files.kt` shows to every app that opens documents.
    pub(super) fn usual(app: &AppHandle) -> tauri::Result<PathBuf> {
        let folder = if cfg!(target_os = "ios") {
            app.path().document_dir()?
        } else {
            app.path().app_data_dir()?
        };
        Ok(folder.join("LosOS"))
    }

    pub(super) fn go_on(app: &AppHandle) {
        let Some(window) = app.get_webview_window("main") else {
            return;
        };
        for kept in saved::load(&app.state::<Shared>().boxes) {
            if let Ok(syncing) = Sync::with(app, kept.url()) {
                if syncing.folder().wanted() {
                    Sync::keep_going(&window, &syncing);
                }
            }
        }
    }

    pub(super) fn keep_going(window: &WebviewWindow, syncing: &Syncing) {
        let (own, shown) = (syncing.clone(), window.clone());
        std::thread::spawn(move || {
            Sync::tell_system(&shown, "startSyncing");
            if let Err(problem) = own.watch(|| true, |_| {}) {
                eprintln!("losos: {}", problem.message());
            }
        });
    }

    pub(super) fn rest(window: &WebviewWindow, _syncing: &Syncing) {
        Sync::tell_system(window, "stopSyncing");
    }

    pub(super) fn device(window: &WebviewWindow) -> String {
        let kind = if cfg!(target_os = "ios") {
            "iPhone"
        } else {
            "Android phone"
        };
        let own = window.path().app_data_dir();
        own.map_or_else(|_| kind.to_string(), |own| Phone::name(&own, kind))
    }

    /// The choice of whether the silence of `mobile/ios` keeps it syncing.
    #[cfg(target_os = "ios")]
    fn stays(window: &WebviewWindow) -> crate::stays::Stays {
        let own = window.path().app_data_dir().unwrap_or_default();
        crate::stays::Stays::within(&own)
    }

    /// What the page is told, with whether syncing outlives a look away.
    #[cfg(target_os = "ios")]
    pub(super) fn and_stays(window: &WebviewWindow, mut said: Value) -> Value {
        said["stays"] = Sync::stays(window).on().into();
        said
    }

    /// Whether syncing goes on in the background, turned the other way.
    pub(crate) fn turn_stays(window: &WebviewWindow) {
        #[cfg(target_os = "ios")]
        {
            let stays = Sync::stays(window);
            stays.turn(!stays.on());
        }
        Sync::tell(window);
    }

    #[cfg(target_os = "android")]
    pub(super) fn show(window: &WebviewWindow, _at: &Path) -> Result<(), Failure> {
        Sync::tell_system(window, "showFiles");
        Ok(())
    }

    #[cfg(target_os = "ios")]
    pub(super) fn show(window: &WebviewWindow, at: &Path) -> Result<(), Failure> {
        use tauri_plugin_opener::OpenerExt;
        window
            .opener()
            .open_url(format!("shareddocuments://{}", at.display()), None::<&str>)
            .map_err(|error| Failure::new("losos::app::folder", error.to_string()))
    }

    /// Call `method` of `MainActivity` (`mobile/android`).
    #[cfg(target_os = "android")]
    fn tell_system(window: &WebviewWindow, method: &'static str) {
        let asked = window.with_webview(move |webview| {
            webview.jni_handle().exec(move |env, activity, _| {
                if env.call_method(activity, method, "()V", &[]).is_err() {
                    let _ = env.exception_clear();
                }
            });
        });
        if let Err(error) = asked {
            eprintln!("losos: {error}");
        }
    }

    #[cfg(target_os = "ios")]
    fn tell_system(_window: &WebviewWindow, _method: &'static str) {}
}
