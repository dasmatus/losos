//! `losos mcp`: the companion's tools, as an AI tool starts them.

use std::collections::HashMap;

use super::{kept_companion, Io};
use crate::agents::companion;
use crate::agents::mcp::Server;
use crate::envelope::Transport;
use crate::problem::{Problem, Result};

impl Io {
    /// Where the session bus is when nothing says: `$XDG_RUNTIME_DIR/bus`, or
    /// `/run/user/<uid>/bus`, where systemd puts it.
    #[cfg(unix)]
    fn session_bus(env: &HashMap<String, String>) -> Option<String> {
        use std::os::unix::fs::MetadataExt;
        let dir = if let Some(dir) = env.get("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
            std::path::PathBuf::from(dir)
        } else {
            let uid = std::fs::metadata("/proc/self").ok()?.uid();
            std::path::PathBuf::from(format!("/run/user/{uid}"))
        };
        let bus = dir.join("bus");
        bus.exists().then(|| format!("unix:path={}", bus.display()))
    }

    /// The session bus is a unix-socket address; the wasm32/browser leg has no
    /// D-Bus session. Window-side ownership lives outside the tui crate.
    #[cfg(not(unix))]
    fn session_bus(_env: &HashMap<String, String>) -> Option<String> {
        None
    }

    /// `losos mcp`: serve the companion's tools on stdin and stdout.
    pub(super) fn mcp(&mut self, host: Option<&str>) -> Result<u8> {
        // An AI tool may start the server with a few variables only (Codex passes
        // HOME, PATH and little else), none saying where the session bus (the
        // keychain's way) is: it is where systemd puts it. Nothing else runs yet.
        if self.var("DBUS_SESSION_BUS_ADDRESS").is_none() {
            if let Some(bus) = Self::session_bus(&self.env) {
                tracing::debug!(%bus, "no session bus in the environment");
                std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &bus);
                self.env.insert("DBUS_SESSION_BUS_ADDRESS".into(), bus);
            }
        }
        let keychain = self.keychain.clone();
        let host = host.map(str::to_string);
        let dir = self.desk().companion_dir()?;
        let lock = dir.join("refresh.lock");
        let connect = move || -> Result<Box<dyn Transport>> {
            let url = kept_companion(keychain.as_ref(), host.as_deref())?.into_url();
            Ok(Box::new(companion::Link::new(
                keychain.clone(),
                &url,
                lock.clone(),
                losos_access::now_secs,
            )))
        };
        let mut server = Server::new(Box::new(connect)).keeping(dir.join("tools.json"));
        let input = std::io::BufReader::new(&mut self.stdin);
        server
            .serve(input, &mut self.out)
            .map_err(|e| Problem::new("losos::mcp", e.to_string()))?;
        Ok(0)
    }
}
