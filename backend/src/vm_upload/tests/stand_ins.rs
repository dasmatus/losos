//! LosOS Cloud and curl, played by a socket and a shell script.

use super::super::cloud_file::CloudFile;
use super::super::edge_pipe::EdgePipe;
use crate::market::Refused;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::mpsc::Sender;
use std::thread::JoinHandle;
use std::time::Duration;

/// LosOS Cloud answering one request.
pub(super) struct Cloud(JoinHandle<Vec<String>>);

impl Cloud {
    /// Answer `status` with `length` promised and `body` sent.
    pub(super) fn answering(status: &str, length: usize, body: Vec<u8>) -> (Self, UnixStream) {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let head = format!("HTTP/1.1 {status}\r\ncontent-length: {length}\r\n\r\n");
        let served = std::thread::spawn(move || {
            let mut reader = BufReader::new(ours.try_clone().unwrap());
            let mut lines = Vec::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
                lines.push(line.trim().to_string());
            }
            let mut stream = ours;
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
            lines
        });
        (Self(served), theirs)
    }

    /// Promise `length`, send `body`, and hold the connection open until the
    /// sender this returns is dropped.
    pub(super) fn stalling(length: usize, body: Vec<u8>) -> (Self, UnixStream, Sender<()>) {
        let (ours, theirs) = UnixStream::pair().unwrap();
        let head = format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\n\r\n");
        let (quiet, over) = std::sync::mpsc::channel();
        let served = std::thread::spawn(move || {
            let mut stream = ours;
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
            let _ = over.recv();
            Vec::new()
        });
        (Self(served), theirs, quiet)
    }

    pub(super) fn asked(self) -> Vec<String> {
        self.0.join().unwrap()
    }

    pub(super) fn image(length: usize) -> Vec<u8> {
        let mut image = b"QFI\xfb".to_vec();
        image.resize(length, 7);
        image
    }

    pub(super) fn refusal(status: &str, body: &[u8]) -> Refused {
        let (_cloud, stream) = Self::answering(status, body.len(), body.to_vec());
        CloudFile::ask(stream, "anna", "disk.qcow2")
            .err()
            .unwrap()
            .downcast::<Refused>()
            .unwrap()
    }
}

/// Whether `kept` stays away for a second: a stand-in that saw the end of
/// its input would have put it there at once.
pub(super) fn never_whole(kept: &Path) -> bool {
    std::thread::sleep(Duration::from_secs(1));
    !kept.exists()
}

/// curl's stand-in: keep what arrives in `kept`, then answer.
pub(super) fn edge(kept: &Path, body: &str, status: u16) -> EdgePipe {
    EdgePipe::of_script(&format!(
        "cat > '{0}.part' && mv '{0}.part' '{0}' && printf '%s\\n{status}' '{body}'",
        kept.display()
    ))
    .unwrap()
}
