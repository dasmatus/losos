//! A stand-in for the box: answers each request with the next of its
//! answers, and keeps what it was asked.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;

use serde_json::{json, Value};

use crate::graph::Graph;

/// One request, as it came.
#[derive(losos_fields::Fields)]
#[fields(get, edit(body))]
pub(crate) struct Asked {
    /// The request line and the headers.
    head: String,
    body: Value,
}

/// The stand-in, while it still answers.
#[derive(losos_fields::Fields)]
#[fields(get(graph), take(graph))]
pub(crate) struct FakeBox {
    graph: Graph,
    asked: JoinHandle<Vec<Asked>>,
}

impl FakeBox {
    /// One that gives `answers` in turn, a status and a body each; no
    /// answer is a connection it closes.
    pub(crate) fn start(answers: Vec<Option<(u16, Value)>>) -> FakeBox {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let asked = std::thread::spawn(move || {
            let turns = answers.into_iter().zip(listener.incoming());
            turns
                .map(|(answer, stream)| FakeBox::turn(answer, stream.unwrap()))
                .collect()
        });
        FakeBox {
            graph: Graph::at(&address, "ada-token"),
            asked,
        }
    }

    /// The answer whose field `name` holds `value`.
    pub(crate) fn field(name: &str, value: &Value) -> (u16, Value) {
        (200, json!({ "data": { name: value } }))
    }

    /// What it was asked, once every answer is given.
    pub(crate) fn asked(self) -> Vec<Asked> {
        self.asked.join().unwrap()
    }

    fn turn(answer: Option<(u16, Value)>, mut stream: TcpStream) -> Asked {
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let (mut head, mut length) = (String::new(), 0);
        while !head.ends_with("\r\n\r\n") {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if let Some(told) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                length = told.trim().parse().unwrap();
            }
            head.push_str(&line);
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        if let Some((status, answer)) = answer {
            let answer = answer.to_string();
            write!(
                stream,
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                answer.len()
            )
            .unwrap();
        }
        Asked {
            head,
            body: serde_json::from_slice(&body).unwrap_or_default(),
        }
    }
}
