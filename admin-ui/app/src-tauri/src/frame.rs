//! The window's frame, which is in the page: `frame.js` draws the buttons
//! and the app's own actions there, and each press comes back as the one
//! command `act`, which only the app's page and the open box may call.

mod look;

use serde::Deserialize;
use tauri::ipc::{CapabilityBuilder, Invoke, InvokeResolver};
use tauri::{AppHandle, Manager, WebviewWindow, Wry};

use crate::desk::Desk;
use crate::menu::Menus;
use crate::sync::Sync;
use crate::terminal::Terminal;
use crate::titlebar::Titlebar;
use crate::window::scale::{Scale, Zoom};
use crate::{Failure, Start};

/// What a press in the page does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Action {
    /// A page is up, or the window changed its size: the answer to every
    /// action says whether the window fills the screen now.
    Shown,
    Drag,
    Minimize,
    Maximize,
    Close,
    SwitchBox,
    SetUp,
    Terminal,
    SyncOn,
    SyncOff,
    OpenFolder,
    ZoomIn,
    ZoomOut,
    ZoomReset,
}

/// The frame's look, as `frame.js` reads it.
pub(crate) struct Frame;

impl Frame {
    /// Answer the page's `act`.
    pub(crate) fn invoked(invoke: Invoke<Wry>) -> bool {
        let named = invoke.message.command() == "act";
        let window = invoke.message.webview_ref().get_webview_window("main");
        let (true, tauri::ipc::InvokeBody::Json(args), Some(window)) =
            (named, invoke.message.payload(), window)
        else {
            return false;
        };
        let (name, given) = (args["name"].clone(), args["given"].clone());
        match name.as_str() {
            Some("menus") => Menus::give(&window, &given),
            Some("text-size") => Scale::follow(&window, given.as_f64()),
            _ => {
                let Ok(action) = Action::deserialize(&name) else {
                    return false;
                };
                Frame::answer(window, action, invoke.resolver);
                return true;
            }
        }
        invoke.resolver.resolve(());
        true
    }

    fn answer(window: WebviewWindow, action: Action, resolver: InvokeResolver<Wry>) {
        let answer = move || match Frame::act(&window, action) {
            Ok(()) => resolver.resolve(window.is_maximized().unwrap_or_default()),
            Err(refused) => resolver.reject(refused),
        };
        // Android's page stands still until this returns, and what an action
        // asks of the window waits for the page.
        #[cfg(mobile)]
        std::thread::spawn(answer);
        #[cfg(desktop)]
        answer();
    }

    pub(crate) fn act(window: &WebviewWindow, action: Action) -> Result<(), Failure> {
        match action {
            Action::Shown => {
                Titlebar::tell(window);
                Sync::tell(window);
                Scale::tell(window);
                #[cfg(target_os = "macos")]
                crate::window::glass::Glass::tell(window);
            }
            Action::SyncOn => Sync::turn(window, true),
            Action::SyncOff => Sync::turn(window, false),
            Action::OpenFolder => Sync::open(window)?,
            Action::ZoomIn => Scale::zoom(window, Zoom::In),
            Action::ZoomOut => Scale::zoom(window, Zoom::Out),
            Action::ZoomReset => Scale::zoom(window, Zoom::Reset),
            Action::SwitchBox => {
                window.state::<Desk>().begin(None);
                Start::open(window.app_handle());
            }
            Action::SetUp => Start::open(window.app_handle()),
            Action::Terminal => {
                let window = window.clone();
                std::thread::spawn(move || Terminal::at(&window));
            }
            #[cfg(desktop)]
            Action::Drag | Action::Minimize | Action::Maximize | Action::Close => {
                return Frame::frame(window, action)
                    .map_err(|error| Failure::new("losos::window", error.to_string()));
            }
            #[cfg(mobile)]
            Action::Drag | Action::Minimize | Action::Maximize | Action::Close => {}
        }
        Ok(())
    }

    #[cfg(desktop)]
    fn frame(window: &WebviewWindow, action: Action) -> tauri::Result<()> {
        match action {
            Action::Drag => window.start_dragging(),
            Action::Minimize => window.minimize(),
            Action::Maximize if window.is_maximized()? => window.unmaximize(),
            Action::Maximize => window.maximize(),
            Action::Close => window.close(),
            _ => Ok(()),
        }
    }

    /// Let the pages of the box at `url`, and no other, call `act`.
    pub(crate) fn admit(app: &AppHandle, url: &str) -> Result<(), Failure> {
        let origin = url
            .parse::<tauri::Url>()
            .map_err(|_| Failure::new("losos::bad_url", "The box's address is not a URL"))?
            .origin()
            .ascii_serialization();
        app.add_capability(
            CapabilityBuilder::new(format!("box-{origin}"))
                .local(false)
                .remote(origin)
                .window("main")
                .permission("losos-bridge:default"),
        )
        .map_err(|error| Failure::new("losos::window", error.to_string()))
    }
}
