//! A small HTTP server for the tests of what LosOS Tag sends: it keeps every
//! request whole and answers each with the same body.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

/// How a request is answered.
#[derive(Clone)]
enum Answer {
    /// This body.
    Body(String),
    /// This body, after a wait long enough to look at the client.
    Late(String),
    /// Bytes until the client hangs up.
    Endless,
}

pub(crate) struct FakeHttp {
    port: u16,
    requests: Receiver<String>,
}

impl FakeHttp {
    pub(crate) fn answering(body: &str) -> Self {
        Self::start(Answer::Body(body.into()))
    }

    pub(crate) fn holding(body: &str) -> Self {
        Self::start(Answer::Late(body.into()))
    }

    pub(crate) fn endless() -> Self {
        Self::start(Answer::Endless)
    }

    fn start(answer: Answer) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let (send, requests) = mpsc::channel();
        std::thread::spawn(move || {
            for stream in listener.incoming().filter_map(Result::ok) {
                let (send, answer) = (send.clone(), answer.clone());
                std::thread::spawn(move || Self::serve(stream, &send, &answer));
            }
        });
        FakeHttp { port, requests }
    }

    pub(crate) fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// The next request, its head and its body.
    pub(crate) fn next(&self) -> String {
        self.requests.recv_timeout(Duration::from_secs(10)).unwrap()
    }

    /// Whether nothing has been sent here.
    pub(crate) fn is_unused(&self) -> bool {
        self.requests.try_recv().is_err()
    }

    fn serve(stream: TcpStream, send: &Sender<String>, answer: &Answer) {
        let mut writer = stream.try_clone().unwrap();
        let mut reader = BufReader::new(stream);
        let (mut head, mut length) = (String::new(), 0usize);
        while !head.ends_with("\r\n\r\n") {
            let from = head.len();
            if reader.read_line(&mut head).unwrap_or(0) == 0 {
                return;
            }
            if let Some((name, value)) = head[from..].split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    length = value.trim().parse().unwrap();
                }
            }
        }
        let mut body = vec![0u8; length];
        reader.read_exact(&mut body).unwrap();
        let _ = send.send(format!("{head}{}", String::from_utf8_lossy(&body)));
        let _ = match answer {
            Answer::Body(body) => Self::write_body(&mut writer, body),
            Answer::Late(body) => {
                std::thread::sleep(Duration::from_secs(3));
                Self::write_body(&mut writer, body)
            }
            Answer::Endless => {
                let _ = writer.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
                while writer.write_all(&[b'x'; 4096]).is_ok() {}
                Ok(())
            }
        };
    }

    fn write_body(writer: &mut TcpStream, body: &str) -> std::io::Result<()> {
        write!(
            writer,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }
}
