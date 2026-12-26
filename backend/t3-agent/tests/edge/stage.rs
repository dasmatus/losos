//! An edge that runs T3 Code for `den` and `loft`, and knows `attic` too.

use std::collections::BTreeMap;
use std::fs;
use std::net::TcpListener;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::edge::Edge;
use super::worker::Worker;

pub(crate) struct Stage {
    folder: PathBuf,
    ports: BTreeMap<&'static str, u16>,
    workers: BTreeMap<&'static str, Worker>,
    edge: Option<Edge>,
}

impl Stage {
    /// No worker runs yet.
    pub(crate) fn new(name: &str) -> Self {
        let folder = format!("losos-t3-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        fs::create_dir_all(folder.join("edge/work")).unwrap();
        for id in ["den", "loft", "attic"] {
            let token = format!("the long token of {id}, which nobody else has\n");
            fs::write(folder.join(format!("{id}.token")), token).unwrap();
        }
        symlink(env!("CARGO_BIN_EXE_losos-t3-shim"), folder.join("claude")).unwrap();
        let door = json!({ "door": folder.join("door.sock") });
        fs::write(folder.join("config.json"), door.to_string()).unwrap();
        let port = Self::three_ports();
        let edge = Edge::start(&folder, &["den", "loft", "attic"], &["den", "loft"], port);
        let stage = Self {
            ports: [("den", port), ("loft", port + 1), ("attic", port + 2)].into(),
            workers: BTreeMap::new(),
            edge: Some(edge),
            folder,
        };
        Self::until("the edge knows the ways to its boxes", || {
            let tunnel = fs::read_to_string(stage.folder.join("tunnel.json"));
            let tunnel = tunnel.unwrap_or_default();
            assert!(!tunnel.contains("attic:t3code"), "{tunnel}");
            tunnel.contains("den:t3code") && tunnel.contains("loft:t3code")
        });
        stage
    }

    /// The first of three free ports in a row.
    fn three_ports() -> u16 {
        loop {
            let first = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = first.local_addr().unwrap().port();
            let next = |more| TcpListener::bind(("127.0.0.1", port.checked_add(more)?)).ok();
            if next(1).is_some() && next(2).is_some() {
                return port;
            }
        }
    }

    /// Start the worker of `id`, with the secret of the box `of`.
    pub(crate) fn work(&mut self, id: &'static str, of: &str) {
        let worker = Worker::start(&self.folder, id, of, self.ports[id]);
        self.workers.insert(id, worker);
    }

    /// Box `id` says how busy it is.
    pub(crate) fn load(&self, id: &str, load: u32) {
        let told = self.call("/heartbeat", id, json!({ "load": load }));
        assert_eq!(told.0, 204);
    }

    fn call(&self, path: &str, id: &str, more: Value) -> (u16, Value) {
        let edge = self.edge.as_ref().unwrap();
        edge.post(path, &self.folder, id, more)
    }

    /// What the edge tells box `id` of its share.
    pub(crate) fn share(&self, id: &str) -> (u16, Value) {
        let (status, told) = self.call("/t3code", id, json!({}));
        (status, told["box"].clone())
    }

    pub(crate) fn sessions(&self, id: &str) -> Value {
        self.share(id).1["sessions"].clone()
    }

    /// Claude as T3 Code starts it, to run `script` on a box.
    pub(crate) fn claude(&self, script: &str) -> Command {
        let mut shim = Command::new(self.folder.join("claude"));
        shim.arg(script)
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

    /// The box a new session runs on.
    pub(crate) fn taken(&self) -> String {
        let output = self.claude("echo $box").output().unwrap();
        let words = String::from_utf8(output.stdout).unwrap();
        assert!(output.status.success(), "{words}");
        words.trim().to_string()
    }

    pub(crate) fn on_edge(&self, name: &str) -> PathBuf {
        self.folder.join("edge/work").join(name)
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
        self.workers.clear();
        drop(self.edge.take());
        let _ = fs::remove_dir_all(&self.folder);
    }
}
