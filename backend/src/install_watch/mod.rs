//! The install's browser watcher: state, addresses, log tail and HTTP/SSE.

pub mod log_tail;
pub mod net;
pub mod server;
pub mod state;

pub use losos_installer_core::watch::measure;

use crate::install_screen::Step;
use log_tail::LogTailer;
use server::ServerHandle;
use state::WatchState;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

macro_rules! global_slot {
    ($type:ty, $init:expr) => {{
        static SLOT: OnceLock<Mutex<$type>> = OnceLock::new();
        SLOT.get_or_init(|| Mutex::new($init))
    }};
}

/// The running watcher, kept alive for the duration of the install.
pub struct ActiveWatch {
    _server: ServerHandle,
    _tailer: LogTailer,
    urls: Vec<String>,
    state: Arc<WatchState>,
}

impl ActiveWatch {
    #[must_use]
    pub fn urls(&self) -> &[String] {
        &self.urls
    }

    #[must_use]
    pub fn state(&self) -> &Arc<WatchState> {
        &self.state
    }
}

impl Drop for ActiveWatch {
    fn drop(&mut self) {
        let Ok(mut stored) = Watch::slot().lock() else {
            return;
        };
        if !stored
            .as_ref()
            .is_some_and(|active| Arc::ptr_eq(active, &self.state))
        {
            return;
        }
        *stored = None;
        drop(stored);
        if let Ok(mut urls) = Watch::url_slot().lock() {
            urls.clear();
        }
    }
}

/// The process-wide watcher entry points.
pub struct Watch;

impl Watch {
    fn slot() -> &'static Mutex<Option<Arc<WatchState>>> {
        global_slot!(Option<Arc<WatchState>>, None)
    }

    fn url_slot() -> &'static Mutex<Vec<String>> {
        global_slot!(Vec<String>, Vec::new())
    }

    fn current() -> Option<Arc<WatchState>> {
        Self::slot().lock().ok().and_then(|guard| guard.clone())
    }

    fn watch_port() -> Option<u16> {
        if let Ok(value) = std::env::var("LOSOS_INSTALL_WATCH_PORT") {
            return value.parse().ok();
        }
        std::env::var_os("LOSOS_INSTALLER_ISO").map(|_| 80)
    }

    /// Start the watcher when the environment asks for it.
    #[must_use]
    pub fn start_from_env(host_name: &str) -> Option<ActiveWatch> {
        let port = Self::watch_port()?;
        if port == 0 {
            return None;
        }
        let ui_dir = std::env::var_os("LOSOS_INSTALL_UI_DIR").map(PathBuf::from);
        let urls = net::Net::browser_urls_for(host_name, port);
        let state = Arc::new(WatchState::new(host_name.to_owned(), urls.clone()));
        let bind = std::net::SocketAddr::from(([0, 0, 0, 0], port));
        let server = match ServerHandle::start_server(bind, Arc::clone(&state), ui_dir) {
            Ok(server) => server,
            Err(error) => {
                eprintln!("losos-install: install watch unavailable: {error:#}");
                return None;
            }
        };
        let tailer = LogTailer::start(crate::install_report::log_path(), Arc::clone(&state));
        if let Ok(mut stored) = Self::slot().lock() {
            *stored = Some(Arc::clone(&state));
        }
        if let Ok(mut stored) = Self::url_slot().lock() {
            stored.clone_from(&urls);
        }
        Some(ActiveWatch {
            _server: server,
            _tailer: tailer,
            urls,
            state,
        })
    }

    /// Replace the watcher's step plan.
    pub fn set_plan(steps: &[Step], drives: Vec<String>, tpm: bool) {
        if let Some(state) = Self::current() {
            state.set_plan(steps, drives, tpm);
        }
    }

    /// Update the watcher's current step, activity and network wait.
    pub fn update_progress(step: usize, activity: Option<String>, network_wait_secs: Option<u64>) {
        if let Some(state) = Self::current() {
            state.update_progress(step, activity, network_wait_secs);
        }
    }

    /// Push one installer log line into the watcher.
    pub fn push_log(line: &str) {
        if let Some(state) = Self::current() {
            state.push_log(line);
        }
    }

    /// Mark the install as succeeded.
    pub fn mark_succeeded(rebooting: bool) {
        if let Some(state) = Self::current() {
            state.mark_succeeded(rebooting);
        }
    }

    /// Mark the install as failed with `error`.
    pub fn mark_failed(error: &str) {
        if let Some(state) = Self::current() {
            state.mark_failed(error.to_owned());
        }
    }

    /// The first browser URL, or none when the watcher is not running.
    #[must_use]
    pub fn primary_url() -> Option<String> {
        Self::url_slot()
            .lock()
            .ok()
            .and_then(|stored| stored.first().cloned())
    }
}
