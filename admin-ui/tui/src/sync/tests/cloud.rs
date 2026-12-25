//! A small cloud for the tests, answering the `WebDAV` calls `losos sync`
//! makes.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use percent_encoding::percent_decode_str;

use super::shelf::{Asked, Shelf};
use crate::computer::Credential;

/// The cloud, answering on a port of its own.
#[derive(losos_fields::Fields)]
#[fields(get(url))]
pub(super) struct Cloud {
    url: String,
    shelf: Arc<Mutex<Shelf>>,
}

impl Cloud {
    pub(super) fn open() -> Cloud {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let shelf = Arc::new(Mutex::new(
            Shelf::default()
                .with_id("cloud-a".into())
                .with_password("secret".into()),
        ));
        let own = Arc::clone(&shelf);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                Cloud::serve(stream, &own);
            }
        });
        Cloud { url, shelf }
    }

    pub(super) fn shelf(&self) -> MutexGuard<'_, Shelf> {
        self.shelf.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn credential(&self) -> Credential {
        Credential::build()
            .url(self.url.clone())
            .user("eva".into())
            .secret("secret".into())
            .location(String::new())
            .done()
    }

    fn serve(mut stream: TcpStream, shelf: &Mutex<Shelf>) {
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut first = String::new();
        reader.read_line(&mut first).unwrap();
        let mut shelf = shelf.lock().unwrap_or_else(PoisonError::into_inner);
        let proof = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            format!("eva:{}", shelf.password()),
        );
        let (mut asked, mut size) = (Asked::default(), 0);
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let Some((name, value)) = line.trim().split_once(": ") else {
                break;
            };
            match name.to_ascii_lowercase().as_str() {
                "content-length" => size = value.parse().unwrap(),
                "if-match" => asked.set_matches(value.trim_matches('"').parse().ok()),
                "if-none-match" => asked.set_fresh(true),
                "authorization" => asked.set_proven(value == format!("Basic {proof}")),
                _ => {}
            }
        }
        reader.take(size).read_to_end(asked.body_mut()).unwrap();
        let mut words = first.split(' ');
        let (method, target) = (words.next().unwrap(), words.next().unwrap());
        let path = target.strip_prefix("/remote.php/dav/files/eva/").unwrap();
        let path = percent_decode_str(path).decode_utf8().unwrap();
        let (status, etag, body) = shelf.answer(method, &path, &asked);
        let head = format!(
            "HTTP/1.1 {status} .\r\nETag: \"{etag}\"\r\nContent-Length: {}\r\n\
             Connection: close\r\n\r\n",
            body.len()
        );
        // A client that hung up has its reasons.
        let _ = stream
            .write_all(head.as_bytes())
            .and_then(|()| stream.write_all(&body));
    }
}
