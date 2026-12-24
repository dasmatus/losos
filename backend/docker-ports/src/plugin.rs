//! The half inside Docker: a managed plugin that tells the gate, every two
//! seconds, which ports are published. It holds no right to change anything.

use crate::docker::Docker;
use crate::published::Published;
use crate::services::Services;
use crate::sockets::Sockets;
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use signal_hook::consts::SIGTERM;

pub(crate) struct Plugin {
    /// Where Docker asks what this is (`config.json` names it).
    socket: PathBuf,
    docker: Docker,
    gate: PathBuf,
}

impl Plugin {
    /// The paths `nix/docker-ports-plugin.nix` mounts.
    pub(crate) fn in_docker() -> Self {
        Self {
            socket: "/run/docker/plugins/ports.sock".into(),
            docker: Docker {
                socket: "/docker.sock".into(),
            },
            gate: "/gate/gate.sock".into(),
        }
    }

    pub(crate) fn run(self) -> io::Result<()> {
        let always = Arc::new(AtomicBool::new(true));
        signal_hook::flag::register_conditional_shutdown(SIGTERM, 0, always)?;
        // Docker waits for this socket before it goes on, also while it
        // starts and answers nobody itself.
        let _ = std::fs::remove_file(&self.socket);
        let listener = UnixListener::bind(&self.socket)?;
        std::thread::spawn(move || Self::introduce(&listener));
        loop {
            // The gate takes back every port when the connection ends.
            let ended = self.report();
            if let Err(error) = ended {
                eprintln!("no ports reported: {error}");
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }

    /// Tells the gate what is published until it goes. While Docker does not
    /// answer nothing is told, and the gate waits half a minute before it
    /// closes the ports: a busy box does not cut anyone off.
    fn report(&self) -> io::Result<()> {
        let mut gate = UnixStream::connect(&self.gate)?;
        gate.set_write_timeout(Some(Duration::from_secs(10)))?;
        let mut services = Services::default();
        loop {
            let sockets = Sockets::read(Path::new("/proc/net"))?;
            match Published::now(&self.docker, &sockets, &mut services) {
                Ok(ports) => writeln!(gate, "{ports}")?,
                Err(error) => eprintln!("Docker does not say its ports: {error}"),
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }

    /// Docker's plugin handshake. It is of no kind Docker calls back.
    fn introduce(listener: &UnixListener) {
        for stream in listener.incoming().flatten() {
            if let Err(error) = Self::answer(&stream) {
                eprintln!("a call from Docker failed: {error}");
            }
        }
    }

    fn answer(mut stream: &UnixStream) -> io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line)?;
        // Docker first only looks whether anyone is there.
        if line.is_empty() {
            return Ok(());
        }
        let body = r#"{"Implements":["ports"]}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/vnd.docker.plugins.v1.2+json\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }
}
