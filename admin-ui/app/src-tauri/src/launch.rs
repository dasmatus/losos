//! How the app starts: with its window, or in the tray alone when the
//! person's session starts it (`--tray`), and on a desktop once at a time.

use std::sync::Arc;

use losos::app::Client;
use losos::i18n::Locale;
use losos::keychain::own::Own;
use tauri::ipc::Invoke;
use tauri::{App, Builder, Manager, Wry};

use crate::bridge::Bridge;
use crate::desk::Desk;
use crate::guard::Guard;
use crate::menu::Menus;
use crate::open::Open;
#[cfg(desktop)]
use crate::resident::Resident;
use crate::setup::Setup;
use crate::start::Start;
use crate::sync::Sync;
use crate::Shared;

pub(crate) struct Launch;

impl Launch {
    /// Run the app until it is quit; `boxes` answers the commands of `lib.rs`.
    pub(crate) fn run(boxes: fn(Invoke) -> bool) {
        // Before the bridge, whose script carries the frame's words.
        losos::i18n::set_locale(Locale::detect(None, |name| std::env::var(name).ok()));
        Launch::plugged(tauri::Builder::default())
            .manage(Desk::default())
            .manage(Start::default())
            .plugin(Bridge::plugin())
            .setup(Launch::set_up)
            .invoke_handler(move |invoke| Setup::invoked(invoke).is_none_or(boxes))
            .build(tauri::generate_context!())
            .expect("the LosOS app could not start")
            .run(|app, event| {
                #[cfg(desktop)]
                Resident::heard(app, &event);
                let _ = (app, event);
            });
    }

    /// The plugins of this platform.
    fn plugged(builder: Builder<Wry>) -> Builder<Wry> {
        #[cfg(target_os = "ios")]
        let builder = builder.plugin(tauri_plugin_opener::init());
        // The first of all, so that a second start ends before it does anything.
        #[cfg(desktop)]
        let builder = builder.plugin(tauri_plugin_single_instance::init(|app, words, _| {
            if !Launch::hidden(words.into_iter()) {
                Resident::open(app);
            }
        }));
        builder
    }

    fn set_up(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
        let own = app.path().app_data_dir()?;
        app.manage(Shared {
            client: Arc::new(Client::new(Own::keychain(&own))),
            boxes: own.join("boxes.json"),
        });
        Guard::start(app.handle())?;
        #[cfg(desktop)]
        let shown = {
            app.manage(Resident::new(&own));
            !Launch::hidden(std::env::args())
        };
        #[cfg(mobile)]
        let shown = true;
        if shown {
            Open::named(&Guard::window(app.handle())?);
        } else {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
        }
        Sync::start(app.handle());
        Menus::add(app);
        Ok(())
    }

    /// Whether these are the words the session starts the app with. An app
    /// from before the tray had itself started with `--sync` and a box.
    #[cfg(desktop)]
    pub(crate) fn hidden(mut words: impl Iterator<Item = String>) -> bool {
        words.any(|word| word == "--tray" || word == "--sync")
    }
}

#[cfg(test)]
mod tests;
