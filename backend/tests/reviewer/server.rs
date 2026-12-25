//! The `losos-repos` a test runs against, started on a port of its own.

use serde_json::json;

use super::{ask, Child, Command, Duration, Instant, Path, Stdio, TcpListener, TcpStream};

/// A running `losos-repos`, stopped when the test lets go of it.
#[derive(losos_fields::Fields)]
#[fields(get(port, admin))]
pub(crate) struct Server {
    child: Child,
    port: u16,
    admin: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    fn free_port() -> u16 {
        TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    /// Two tests can be handed the same free port. The loser cannot bind
    /// it and exits, while the port answers from the other test's server,
    /// so a server that exits is started again on another port.
    pub(crate) fn start(dir: &Path, model_url: Option<&str>) -> Self {
        for _ in 0..5 {
            let port = Self::free_port();
            let child = Self::spawn(dir, port, model_url);
            if let Some(server) = Self::ready(dir, port, child) {
                return server;
            }
        }
        panic!("losos-repos did not get a port in five tries");
    }

    fn spawn(dir: &Path, port: u16, model_url: Option<&str>) -> Child {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_losos-repos"));
        cmd.args(["serve", "--state-dir"])
            .arg(dir.join("state"))
            .args(["--listen", &format!("127.0.0.1:{port}")])
            .stderr(Stdio::null())
            .env_remove("LOSOS_REVIEWER_URL");
        if let Some(url) = model_url {
            cmd.env("LOSOS_REVIEWER_URL", url)
                .env("LOSOS_REVIEWER_MODEL", "qwen2.5-coder:1.5b")
                .env("LOSOS_REVIEWER_CONTEXT", "12288");
        }
        cmd.spawn().unwrap()
    }

    /// The server once it takes its own admin token, or nothing when it
    /// exited first.
    fn ready(dir: &Path, port: u16, mut child: Child) -> Option<Self> {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if child.try_wait().unwrap().is_some() {
                return None;
            }
            if let Some(admin) = Self::own_token(dir, port) {
                return Some(Self { child, port, admin });
            }
            assert!(Instant::now() < deadline, "losos-repos did not start");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn own_token(dir: &Path, port: u16) -> Option<String> {
        let kept = std::fs::read_to_string(dir.join("state/admin-token")).ok()?;
        let admin = kept.trim().to_string();
        TcpStream::connect(("127.0.0.1", port)).ok()?;
        let auth = format!("token {admin}");
        let (status, _) = ask(port, "adminAccounts", Some(&auth), json!({}));
        (status == 200).then_some(admin)
    }
}
