//! A running registrar.

use std::fs;
use std::io::{Read as _, Write as _};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::thread::{self, JoinHandle};

use losos_registrar::opts::{parse, Mode, ServeOpts};
use losos_registrar::server;
use serde_json::{json, Value};
use tokio::sync::oneshot;

pub(crate) struct Edge {
    api: SocketAddr,
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Edge {
    /// Serve the tenants `ids`. Those `listed` run agents, the first at
    /// `port` and the others at the ones after it.
    pub(crate) fn start(folder: &Path, ids: &[&str], listed: &[&str], port: u16) -> Self {
        let tenants = ids.iter().map(|id| {
            let about = json!({
                "hostname": format!("{id}.edge.test"),
                "token_file": folder.join(format!("{id}.token")),
                "cluster": false,
                "market": false,
            });
            ((*id).to_string(), about)
        });
        let tenants = Value::Object(tenants.collect()).to_string();
        fs::write(folder.join("tenants.json"), tenants).unwrap();
        let opts = Self::opts(folder, listed, port);
        let (stop, stopped) = oneshot::channel();
        let (tell, told) = std::sync::mpsc::channel();
        let thread = thread::spawn(move || {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await;
                let listener = listener.unwrap();
                tell.send(listener.local_addr().unwrap()).unwrap();
                let app = server::build(opts).await.unwrap();
                let stopped = async { drop(stopped.await) };
                server::serve_app(app, listener, None, stopped)
                    .await
                    .unwrap();
            });
        });
        let edge = Self {
            api: told.recv().unwrap(),
            stop: Some(stop),
            thread: Some(thread),
        };
        for id in ids {
            let about = json!({ "hostname": format!("{id}.edge.test") });
            assert_eq!(edge.post("/register", folder, id, about).0, 200);
        }
        edge
    }

    fn opts(folder: &Path, listed: &[&str], port: u16) -> ServeOpts {
        let file = |name: &str| folder.join(name).display().to_string();
        let last = port + u16::try_from(listed.len()).unwrap() - 1;
        let words = [
            "serve".into(),
            "--registry".into(),
            file("registry.json"),
            "--tunnel-config".into(),
            file("tunnel.json"),
            "--tenants-file".into(),
            file("tenants.json"),
            "--port-range".into(),
            "50000-50100".into(),
            "--reconcile-interval".into(),
            "1".into(),
            "--t3code-socket".into(),
            file("door.sock"),
            "--t3code-boxes".into(),
            listed.join(","),
            "--t3code-port-range".into(),
            format!("{port}-{last}"),
        ];
        match parse(words.to_vec()) {
            Ok(Mode::Serve(opts)) => *opts,
            Ok(_) => panic!("not the options of `serve`"),
            Err(why) => panic!("{why:?}"),
        }
    }

    /// Call the edge as the box `id` does.
    pub(crate) fn post(&self, path: &str, folder: &Path, id: &str, more: Value) -> (u16, Value) {
        let mut body = more;
        body["appliance_id"] = id.into();
        let token = fs::read_to_string(folder.join(format!("{id}.token"))).unwrap();
        body["token"] = token.trim().into();
        let body = body.to_string();
        let mut stream = TcpStream::connect(self.api).unwrap();
        write!(
            stream,
            "POST {path} HTTP/1.1\r\nHost: edge.test\r\nConnection: close\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        (status, serde_json::from_str(body).unwrap_or(Value::Null))
    }
}

impl Drop for Edge {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            let ended = thread.join();
            assert!(ended.is_ok() || thread::panicking(), "the edge failed");
        }
    }
}
