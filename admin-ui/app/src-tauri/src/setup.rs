//! The native page's calls over `losos`: get it, sign in with it, and set
//! up this computer. `lib.rs` keeps the ones that find and open a box.

use std::path::PathBuf;

use losos::app::Program;
use losos::self_update::release::Release;
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::ipc::{Invoke, InvokeBody, InvokeMessage};
use tauri::{Manager, WebviewWindow, Wry};

use crate::desk::{Desk, Part, Place, Stage, Step};
use crate::guard::Guard;
use crate::open::Open;
use crate::terminal::Terminal;
use crate::work::Work;
use crate::{Failure, Shared};

/// What the page asks for (src/native/desk.ts).
#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
enum Ask {
    Desk,
    /// Whether releases carry a `losos` for this computer, and it is here.
    LososState,
    /// Download `losos` from the latest release.
    LososGet,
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
            Ask::Desk => Ok(json!(desk.view())),
            Ask::LososState => {
                let published = Setup::published();
                let found = published && Setup::find(window)?.is_some();
                Ok(json!({ "published": published, "found": found }))
            }
            Ask::LososGet => {
                let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
                Program::download(&Setup::releases(), &Setup::home(window)?, os, arch)?;
                Ok(Value::Null)
            }
            Ask::SignIn { url, accepted } => {
                let shared = window.state::<Shared>();
                let accepted = accepted.as_deref();
                let probe = Open::check(&shared.client, &shared.boxes, &url, accepted)?;
                window.state::<Guard>().hold(window, &probe)?;
                desk.begin(Some(Place {
                    url: probe.url,
                    pin: probe.certificate,
                }));
                Setup::work(window)?.sign_in().map(|()| Value::Null)
            }
            Ask::Tools => Ok(json!(Setup::work(window)?.tools()?)),
            Ask::SetUp { parts, tools } => Setup::start(window, parts, tools).map(|()| Value::Null),
            Ask::Enter => {
                let (place, _) = desk.place().ok_or_else(Setup::nowhere)?;
                Open::navigate(window, &place.url).map(|()| Value::Null)
            }
            Ask::OpenTerminal => {
                let work = Setup::work(window)?;
                Terminal::open(work.program.path(), &work.place.url).map(|()| Value::Null)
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

    /// Whether releases carry a `losos` for this computer.
    pub(crate) fn published() -> bool {
        Program::published(std::env::consts::OS, std::env::consts::ARCH)
    }

    /// Where releases are listed; a debug build can be shown others.
    fn releases() -> String {
        let shown = std::env::var("LOSOS_SELF_UPDATE_API").ok();
        shown
            .filter(|_| cfg!(debug_assertions))
            .unwrap_or_else(|| Release::api_base().to_string())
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
        Ok(Work {
            window: window.clone(),
            program: Setup::find(window)?.ok_or_else(missing)?,
            place,
            visit,
        })
    }

    /// Start setting up `parts`; the page follows along on the desk.
    fn start(window: &WebviewWindow, parts: Vec<Part>, tools: Vec<String>) -> Result<(), Failure> {
        let work = Setup::work(window)?;
        let desk = window.state::<Desk>();
        let known = desk.view().tools;
        if tools.iter().any(|id| known.iter().all(|t| t.id != *id)) {
            return Err(Failure::new("losos::app::tool", "That tool is not here"));
        }
        let steps = parts
            .iter()
            .map(|part| Step {
                part: *part,
                stage: Stage::Waiting,
                detail: None,
            })
            .collect();
        if desk.claim(work.visit, steps) {
            std::thread::spawn(move || work.set_up(&parts, &tools));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_is_read_with_its_arguments_and_others_are_left() {
        let read = |name: &str, args: Value| Ask::read(name, &InvokeBody::Json(args));
        assert!(matches!(read("desk", json!({})), Some(Ask::Desk)));
        assert!(matches!(
            read("sign_in", json!({ "url": "https://a", "accepted": null })),
            Some(Ask::SignIn { url, accepted: None }) if url == "https://a"
        ));
        assert!(matches!(
            read("set_up", json!({ "parts": ["repos", "agents"], "tools": ["codex"] })),
            Some(Ask::SetUp { parts, tools })
                if parts == [Part::Repos, Part::Agents] && tools == ["codex"]
        ));
        assert!(read("set_up", json!({ "parts": ["sudo"], "tools": [] })).is_none());
        assert!(read("open_box", json!({ "url": "https://a" })).is_none());
    }
}
