//! One edge and one box in a temporary folder.

use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::io::{BufRead as _, BufReader};
use std::net::{Ipv4Addr, SocketAddr};
use std::os::unix::fs::{symlink, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use losos_t3_core::Secret;

use super::door::Door;

pub(crate) struct Stage {
    folder: PathBuf,
    worker: Child,
    address: SocketAddr,
    door: Door,
}

impl Stage {
    /// Where the machine finds what the edge has on `127.0.0.1`.
    pub(crate) fn loopback() -> Ipv4Addr {
        Ipv4Addr::new(127, 0, 0, 2)
    }

    pub(crate) fn secret(token: &str) -> Secret {
        Secret::of_token(token).unwrap()
    }

    pub(crate) fn new() -> Self {
        Self::with("the token", |_| {})
    }

    /// The door believes the box has the proxy token `token`, and `before`
    /// lays out the two homes.
    pub(crate) fn with(token: &str, before: impl Fn(&Path)) -> Self {
        Self::open(token, None, before)
    }

    /// The agents run as `user`, two numbers with a colon between them.
    pub(crate) fn for_user(user: &str, before: impl Fn(&Path)) -> Self {
        Self::open("the token", Some(user), before)
    }

    fn open(token: &str, user: Option<&str>, before: impl Fn(&Path)) -> Self {
        // One at a time in each test, and each test has its own thread.
        let thread = format!("{:?}", std::thread::current().id());
        let number: String = thread.chars().filter(char::is_ascii_digit).collect();
        let name = format!("losos-t3-{}-{number}", std::process::id());
        // Another user may not enter a temporary folder of one's own.
        let temporary = user.map_or_else(std::env::temp_dir, |_| "/tmp".into());
        let folder = temporary.join(name);
        for name in ["edge/work", "worker", "agents", "shims"] {
            fs::create_dir_all(folder.join(name)).unwrap();
        }
        // The machine does as it is told: its agents are shells.
        for name in ["codex", "claude", "opencode"] {
            let agent = folder.join("agents").join(name);
            fs::write(&agent, "#!/bin/sh\neval \"$1\"\n").unwrap();
            fs::set_permissions(&agent, Permissions::from_mode(0o755)).unwrap();
            let shim = env!("CARGO_BIN_EXE_losos-t3-shim");
            symlink(shim, folder.join("shims").join(name)).unwrap();
        }
        fs::write(folder.join("secret"), Self::secret("the token").hex()).unwrap();
        before(&folder);
        let (worker, address) = Self::worker(&folder, user);
        let socket = folder.join("door.sock");
        let config = format!(
            r#"{{"door":"{}","versions":{{"codex":"codex-cli 1.2.3"}}}}"#,
            socket.display()
        );
        fs::write(folder.join("config.json"), config).unwrap();
        Self {
            door: Door::open(&socket, address, Self::secret(token)),
            folder,
            worker,
            address,
        }
    }

    /// The stand-in agents first, and no folder with a real one: a test that
    /// takes a stand-in away must not find the computer's own.
    fn path(folder: &Path) -> OsString {
        let host = std::env::var_os("PATH").unwrap();
        let rest = std::env::split_paths(&host).filter(|dir| {
            ["codex", "claude", "opencode"]
                .iter()
                .all(|agent| !dir.join(agent).exists())
        });
        std::env::join_paths(std::iter::once(folder.join("agents")).chain(rest)).unwrap()
    }

    fn worker(folder: &Path, user: Option<&str>) -> (Child, SocketAddr) {
        let mut worker = Command::new(env!("CARGO_BIN_EXE_losos-t3-worker"))
            .env("PATH", Self::path(folder))
            .env("LOSOS_T3_LISTEN", "127.0.0.1:0")
            .env("LOSOS_T3_LOOPBACK", Self::loopback().to_string())
            .env("LOSOS_T3_SECRET_FILE", folder.join("secret"))
            .env("LOSOS_T3_HOME", folder.join("edge"))
            .env("LOSOS_T3_HOME_AT", folder.join("worker"))
            .env("RUNTIME_DIRECTORY", folder)
            .envs(user.map(|user| ("LOSOS_T3_USER", user)))
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        let mut output = BufReader::new(worker.stdout.take().unwrap());
        output.read_line(&mut line).unwrap();
        let address = line.trim().rsplit(' ').next().unwrap().parse().unwrap();
        (worker, address)
    }

    pub(crate) fn door(&self) -> &Door {
        &self.door
    }

    pub(crate) fn worker_id(&self) -> u32 {
        self.worker.id()
    }

    pub(crate) fn address(&self) -> SocketAddr {
        self.address
    }

    /// A path in the edge's project.
    pub(crate) fn on_edge(&self, name: &str) -> PathBuf {
        self.folder.join("edge/work").join(name)
    }

    /// The same path in the machine.
    pub(crate) fn on_worker(&self, name: &str) -> PathBuf {
        self.folder.join("worker/work").join(name)
    }

    /// The shim as T3 Code starts it, with pipes.
    pub(crate) fn shim(&self, program: &str, words: &[&str]) -> Command {
        let mut shim = Command::new(self.folder.join("shims").join(program));
        shim.args(words)
            .current_dir(self.on_edge(""))
            .env("HOME", self.folder.join("edge"))
            .env("LOSOS_T3_CONFIG", self.folder.join("config.json"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // Where the machine running the tests keeps its own agents.
        for name in [
            "CLAUDE_CONFIG_DIR",
            "CODEX_HOME",
            "XDG_CONFIG_HOME",
            "XDG_DATA_HOME",
            "XDG_STATE_HOME",
        ] {
            shim.env_remove(name);
        }
        shim
    }

    /// Claude, which for these tests runs `script` on the box.
    pub(crate) fn claude(&self, script: &str) -> Command {
        self.shim("claude", &[script])
    }

    /// Wait until `done`, for ten seconds at most.
    pub(crate) fn until(what: &str, mut done: impl FnMut() -> bool) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(10), "not yet: {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = self.worker.kill();
        let _ = self.worker.wait();
        self.door.cut();
        let _ = fs::remove_dir_all(&self.folder);
    }
}
