//! The native page's calls over `losos`: install it, sign in, set up this computer,
//! and ask an edge for the person's box. `lib.rs` finds and opens boxes.

use std::path::PathBuf;

use losos::app::Program;
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::ipc::{Invoke, InvokeBody, InvokeMessage};
use tauri::{Manager, WebviewWindow, Wry};

use crate::desk::{Desk, Part, Place, Stage, Step};
use crate::guard::Guard;
use crate::open::Open;
use crate::sandbox::Sandbox;
use crate::saved::Saved;
use crate::terminal::Terminal;
use crate::work::Work;
use crate::{Failure, Shared};

/// What the page asks for (src/native/desk.ts).
#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
enum Ask {
    Desk,
    /// Whether there is a `losos` for this computer, and it is here.
    LososState,
    /// Copy the app's own `losos` to where other programs find it.
    LososInstall,
    SignIn {
        url: String,
        accepted: Option<String>,
    },
    Tools,
    SetUp {
        parts: Vec<Part>,
        tools: Vec<String>,
    },
    /// Leave the native page for the box.
    Enter,
    OpenTerminal,
    /// Edges here that take people to boxes the app knows.
    Edges,
    /// The box the edge at `url` takes `name` to.
    EdgeBox {
        url: String,
        name: String,
    },
}

impl Ask {
    /// The call in `message`, or `None` for one that is `lib.rs`'s.
    fn read(command: &str, payload: &InvokeBody) -> Option<Ask> {
        let InvokeBody::Json(Value::Object(args)) = payload else {
            return None;
        };
        let mut args = args.clone();
        args.insert("command".into(), command.into());
        serde_json::from_value(Value::Object(args)).ok()
    }

    fn answer(self, window: &WebviewWindow) -> Result<Value, Failure> {
        let desk = window.state::<Desk>();
        match self {
            Ask::Desk => Ok(json!(desk.start(|| Shared::last(window)))),
            Ask::LososState => {
                let published = Setup::published();
                let found = published && Setup::find(window)?.is_some();
                Ok(json!({ "published": published, "found": found }))
            }
            Ask::LososInstall => {
                Program::install(&Setup::carried()?, &Setup::home(window)?)?;
                Ok(Value::Null)
            }
            Ask::SignIn { url, accepted } => {
                let shared = window.state::<Shared>();
                let accepted = accepted.as_deref();
                let probe = Open::check(&shared.client, &shared.boxes, &url, accepted)?;
                window.state::<Guard>().hold(window, &probe)?;
                desk.begin(Some(Place::new(
                    probe.url().clone(),
                    probe.certificate().clone(),
                )));
                Setup::work(window)?.sign_in().map(|()| Value::Null)
            }
            Ask::Tools => Ok(json!(Setup::work(window)?.tools()?)),
            Ask::SetUp { parts, tools } => Setup::start(window, parts, tools).map(|()| Value::Null),
            Ask::Enter => {
                let (place, _) = desk.place().ok_or_else(Setup::nowhere)?;
                Open::navigate(window, place.url()).map(|()| Value::Null)
            }
            Ask::OpenTerminal => {
                let work = Setup::work(window)?;
                Terminal::open(work.program().path(), work.place().url()).map(|()| Value::Null)
            }
            Ask::Edges => {
                let shared = window.state::<Shared>();
                let saved = Saved::urls(&shared.boxes);
                Ok(json!(shared.client.edges(3_000, &saved)?))
            }
            Ask::EdgeBox { url, name } => {
                let shared = window.state::<Shared>();
                Ok(json!(shared.client.sent_by(&url, &name)?))
            }
        }
    }
}

/// What the calls share.
pub(crate) struct Setup;

impl Setup {
    /// Answer the page's call on the blocking pool, or give it back when it
    /// is none of these. Tauri has already turned away any page but the
    /// app's own.
    pub(crate) fn invoked(invoke: Invoke<Wry>) -> Option<Invoke<Wry>> {
        let message: &InvokeMessage<Wry> = &invoke.message;
        let window = message.webview_ref().get_webview_window("main");
        let (Some(ask), Some(window)) = (Ask::read(message.command(), message.payload()), window)
        else {
            return Some(invoke);
        };
        let resolver = invoke.resolver;
        tauri::async_runtime::spawn_blocking(move || match ask.answer(&window) {
            Ok(value) => resolver.resolve(value),
            Err(refused) => resolver.reject(refused),
        });
        None
    }

    /// Whether there is a `losos` this app can set the computer up with.
    pub(crate) fn published() -> bool {
        !Sandbox::here() && Program::published(std::env::consts::OS, std::env::consts::ARCH)
    }

    /// The `losos` the `AppImage` carries. Not beside the app: that folder is
    /// on its `PATH`, and `find` would take a `losos` that goes with the app.
    fn carried() -> Result<PathBuf, Failure> {
        std::env::current_exe()
            .map(|app| app.with_file_name("../libexec/losos"))
            .map_err(|e| Failure::new("losos::app::carried", e.to_string()))
    }

    fn home(window: &WebviewWindow) -> Result<PathBuf, Failure> {
        window
            .path()
            .home_dir()
            .map_err(|e| Failure::new("losos::app::home", e.to_string()))
    }

    fn find(window: &WebviewWindow) -> Result<Option<Program>, Failure> {
        let search = std::env::var_os("PATH").unwrap_or_default();
        Ok(Program::find(&Setup::home(window)?, &search))
    }

    fn nowhere() -> Failure {
        Failure::new("losos::app::nowhere", "No box is open")
    }

    /// `losos` and the box the window is at.
    pub(crate) fn work(window: &WebviewWindow) -> Result<Work, Failure> {
        let desk = window.state::<Desk>();
        let (place, visit) = desk.place().ok_or_else(Setup::nowhere)?;
        let missing = || Failure::new("losos::app::program", "losos is not on this computer");
        Ok(Work::build()
            .window(window.clone())
            .program(Setup::find(window)?.ok_or_else(missing)?)
            .place(place)
            .visit(visit)
            .done())
    }

    /// Start setting up `parts`; the page follows along on the desk.
    fn start(window: &WebviewWindow, parts: Vec<Part>, tools: Vec<String>) -> Result<(), Failure> {
        let work = Setup::work(window)?;
        let desk = window.state::<Desk>();
        let known = desk.view().into_tools();
        if tools.iter().any(|id| known.iter().all(|t| *t.id() != *id)) {
            return Err(Failure::new("losos::app::tool", "That tool is not here"));
        }
        let steps = parts
            .iter()
            .map(|part| {
                Step::build()
                    .part(*part)
                    .stage(Stage::Waiting)
                    .detail(None)
                    .done()
            })
            .collect();
        if desk.claim(work.visit(), steps) {
            std::thread::spawn(move || work.set_up(&parts, &tools));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
