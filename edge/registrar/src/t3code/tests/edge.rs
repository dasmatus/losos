//! A door with boxes behind it, each a listener on this machine.

use std::path::PathBuf;
use std::sync::Arc;

use losos_t3_core::{EnvAnswer, EnvAsk, Frame, Head, WorkerSide};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::{TcpListener, TcpStream, UnixStream};

use super::{opts, tenant};
use crate::identity::random_hex;
use crate::t3code::worker::Nonce;
use crate::t3code::{Secret, T3Code};

/// How the worker on one box behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Worker {
    /// Says who it is, then repeats what it hears.
    Echo,
    /// Says who it is, answers one environment frame, and hangs up.
    Env,
    /// Has another box's secret.
    Stranger,
    /// Takes the connection and says nothing, as a tunnel to a box that
    /// is away does.
    Silent,
    /// Nothing listens.
    Gone,
}

#[derive(losos_fields::Fields)]
#[fields(get(code))]
pub(super) struct Edge {
    code: Arc<T3Code>,
    socket: PathBuf,
}

impl Edge {
    /// Each box's id is its token as well.
    pub(super) async fn start(boxes: &[(&str, Worker)]) -> Self {
        let listeners = Self::row(boxes.len()).await;
        let first = listeners[0].local_addr().expect("an address").port();
        for (listener, (id, worker)) in listeners.into_iter().zip(boxes) {
            let secret = Secret::of_token(match worker {
                Worker::Stranger => "the token of another box",
                _ => id,
            })
            .expect("a secret");
            if *worker != Worker::Gone {
                tokio::spawn(Self::listen(listener, *worker, secret));
            }
        }
        let name = random_hex(8).expect("random bytes");
        let socket = std::env::temp_dir().join(format!("losos-t3-{name}.sock"));
        let ids: Vec<&str> = boxes.iter().map(|(id, _)| *id).collect();
        let code = T3Code::open(&opts(socket.clone(), &ids, first)).expect("the door opens");
        let mut live: Vec<_> = ids.iter().map(|id| tenant(id, id)).collect();
        code.assign(&mut live);
        Self {
            code: Arc::new(code),
            socket,
        }
    }

    /// `count` listeners on ports in a row.
    async fn row(count: usize) -> Vec<TcpListener> {
        loop {
            let first = TcpListener::bind("127.0.0.1:0").await.expect("a port");
            let from = first.local_addr().expect("an address").port();
            let mut row = vec![first];
            while row.len() < count {
                let next = u16::try_from(row.len()).ok();
                let Some(port) = next.and_then(|next| from.checked_add(next)) else {
                    break;
                };
                match TcpListener::bind(("127.0.0.1", port)).await {
                    Ok(next) => row.push(next),
                    Err(_) => break,
                }
            }
            if row.len() == count {
                return row;
            }
        }
    }

    async fn listen(listener: TcpListener, worker: Worker, secret: Secret) {
        loop {
            let (stream, _) = listener.accept().await.expect("a connection");
            let secret = secret.clone();
            tokio::spawn(async move {
                let mut door = BufReader::new(stream);
                let mut hello = [0; 32];
                door.read_exact(&mut hello).await.expect("a hello");
                if worker == Worker::Silent {
                    std::future::pending::<()>().await;
                }
                let nonce = Nonce::fresh().expect("random bytes");
                let side = WorkerSide::new(secret, hello, nonce);
                door.write_all(&side.reply()).await.expect("sent");
                let mut proof = [0; 32];
                if door.read_exact(&mut proof).await.is_err() {
                    return;
                }
                side.check(&proof).expect("the edge has the secret");
                if worker == Worker::Env {
                    Self::answer_env(&mut door).await;
                    return;
                }
                let mut heard = [0; 64];
                while let Ok(count @ 1..) = door.read(&mut heard).await {
                    if door.write_all(&heard[..count]).await.is_err() {
                        break;
                    }
                }
            });
        }
    }

    async fn answer_env(door: &mut BufReader<TcpStream>) {
        let mut head = [0_u8; 5];
        door.read_exact(&mut head).await.expect("a frame head");
        let head = Head::read(head).expect("a frame head");
        let mut body = vec![0_u8; head.length()];
        door.read_exact(&mut body).await.expect("a frame body");
        let Frame::EnvAsk(ask) = head.frame(&body).expect("an ask") else {
            panic!("not an environment ask");
        };
        let message = match ask {
            EnvAsk::ListDir { path } => format!("listed {path}"),
            _ => "env".to_string(),
        };
        let frame = Frame::EnvAnswer(EnvAnswer::Error { message }).write();
        let frame = frame.expect("an answer frame");
        door.write_all(&frame).await.expect("sent");
    }

    pub(super) async fn connect(&self) -> BufReader<UnixStream> {
        let stream = UnixStream::connect(&self.socket).await;
        BufReader::new(stream.expect("the door is open"))
    }

    /// Ask for a session, and the door's line back.
    pub(super) async fn ask(&self, line: &str) -> (BufReader<UnixStream>, String) {
        let mut shim = self.connect().await;
        shim.write_all(line.as_bytes()).await.expect("sent");
        let answer = Self::answer(&mut shim).await;
        (shim, answer)
    }

    pub(super) async fn answer(shim: &mut BufReader<UnixStream>) -> String {
        let mut answer = String::new();
        shim.read_line(&mut answer).await.expect("an answer");
        answer.trim_end().to_string()
    }

    pub(super) fn sessions(&self, id: &str) -> u32 {
        let share = self.code.boxes.share(id, std::time::Instant::now());
        let share = serde_json::to_value(share).expect("json");
        serde_json::from_value(share["sessions"].clone()).expect("a number")
    }
}

impl Drop for Edge {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.socket);
    }
}
