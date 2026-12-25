//! The mesh a test edge sells storage on: its Docker, and a server on the
//! edge's one storage port that answers as an order's `rest-server` does.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use losos_registrar::opts::ServeOpts;
use losos_registrar::storage::Links;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::AbortHandle;

use super::engine_stub::EngineStub;
use super::TempDir;

/// Served until the test ends, so an edge can be stopped and started on it.
#[derive(losos_fields::Fields)]
#[fields(get(engine), edit(engine))]
pub struct Mesh {
    engine: EngineStub,
    dir: TempDir,
    port: u16,
    /// The tunnel server the edge runs, and the task that serves it.
    tunnel: (SocketAddr, Option<AbortHandle>),
    servers: AbortHandle,
    up: Arc<AtomicBool>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Mesh {
    /// A mesh whose storage servers answer when `up`.
    ///
    /// # Panics
    /// The socket or the port cannot be bound.
    pub async fn start(up: bool) -> Self {
        let dir = TempDir::new("mesh");
        let engine = EngineStub::at(&dir.join("docker.sock"), Vec::new());
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let port = listener.local_addr().expect("local_addr").port();
        let up = Arc::new(AtomicBool::new(up));
        let asked = Arc::default();
        let serving = tokio::spawn(Self::serve(listener, up.clone(), Arc::clone(&asked)));
        let mut mesh = Self {
            engine,
            dir,
            port,
            tunnel: (SocketAddr::from(([127, 0, 0, 1], 0)), None),
            servers: serving.abort_handle(),
            up,
            asked,
        };
        mesh.open_tunnel().await;
        mesh
    }

    /// Start the tunnel server, where it was before if it ran already.
    ///
    /// # Panics
    /// Its port cannot be bound.
    pub async fn open_tunnel(&mut self) {
        let listener = TcpListener::bind(self.tunnel.0).await.expect("a port");
        let at = listener.local_addr().expect("local_addr");
        let task = tokio::spawn(async move { while listener.accept().await.is_ok() {} });
        self.tunnel = (at, Some(task.abort_handle()));
    }

    /// Stop the tunnel server.
    pub fn close_tunnel(&mut self) {
        if let Some(task) = self.tunnel.1.take() {
            task.abort();
        }
    }

    /// The seller's box drops its link: the tunnel shuts the port its
    /// storage servers were reached on, for good.
    pub fn unlink(&self) {
        self.servers.abort();
    }

    /// What an edge on this mesh is started with.
    ///
    /// # Panics
    /// The edge's market is off.
    pub fn options(&self) -> impl FnOnce(&mut ServeOpts) + Send + 'static {
        let socket = self.dir.join("docker.sock");
        let links = Links::new((self.port, self.port), self.tunnel.0);
        move |opts| {
            opts.set_engine_socket(Some(socket));
            let market = opts.market_mut().as_mut().expect("the market is on");
            market.set_storage(links);
        }
    }

    /// Whether the storage servers answer from now on.
    pub fn answer(&self, up: bool) {
        self.up.store(up, Ordering::Relaxed);
    }

    /// The head of every request a storage server was sent.
    ///
    /// # Panics
    /// A request to the server panicked.
    #[must_use]
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().expect("requests").clone()
    }

    async fn serve(listener: TcpListener, up: Arc<AtomicBool>, asked: Arc<Mutex<Vec<String>>>) {
        while let Ok((stream, _)) = listener.accept().await {
            // Silence is what the tunnel gives for a server that is not
            // there on a box that is: the connection opens, and closes again.
            if up.load(Ordering::Relaxed) {
                tokio::spawn(Self::one(stream, Arc::clone(&asked)));
            }
        }
    }

    async fn one(mut stream: TcpStream, asked: Arc<Mutex<Vec<String>>>) {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            match stream.read_u8().await {
                Ok(byte) => head.push(byte),
                Err(_) => return,
            }
        }
        let head = String::from_utf8_lossy(&head).into_owned();
        asked.lock().expect("requests").push(head);
        let answer = "HTTP/1.1 200 OK\r\ncontent-length: 5\r\nconnection: close\r\n\r\nstub\n";
        let _ = stream.write_all(answer.as_bytes()).await;
    }
}
