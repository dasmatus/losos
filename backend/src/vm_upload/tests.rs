//! A copy from LosOS Cloud to the edge, with a socket for the one and a
//! shell script for the other.

use super::cloud_copy::CloudCopies;
use super::cloud_file::CloudFile;
use super::edge_pipe::EdgePipe;
use super::Answer;
use crate::market::Refused;
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread::JoinHandle;

/// LosOS Cloud answering one request.
struct Cloud(JoinHandle<Vec<String>>);

impl Cloud {
    /// Answer `status` with `length` promised and `body` sent.
    fn answering(status: &str, length: usize, body: Vec<u8>) -> (Self, UnixStream) {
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

    fn asked(self) -> Vec<String> {
        self.0.join().unwrap()
    }

    fn image(length: usize) -> Vec<u8> {
        let mut image = b"QFI\xfb".to_vec();
        image.resize(length, 7);
        image
    }

    fn refusal(status: &str, body: &[u8]) -> Refused {
        let (_cloud, stream) = Self::answering(status, body.len(), body.to_vec());
        CloudFile::ask(stream, "anna", "disk.qcow2")
            .err()
            .unwrap()
            .downcast::<Refused>()
            .unwrap()
    }
}

/// curl's stand-in: keep what arrives in `kept`, then answer.
fn edge(kept: &Path, body: &str, status: u16) -> EdgePipe {
    EdgePipe::of_script(&format!(
        "cat > '{0}.part' && mv '{0}.part' '{0}' && printf '%s\\n{status}' '{body}'",
        kept.display()
    ))
    .unwrap()
}

#[test]
fn a_file_goes_from_the_callers_cloud_to_the_edge_whole() {
    let dir = assert_fs::TempDir::new().unwrap();
    let kept = dir.path().join("kept");
    let image = Cloud::image(700_000);
    let (cloud, stream) = Cloud::answering("200 OK", image.len(), image.clone());
    let file = CloudFile::ask(stream, "anna", "Images/a b\r\nX: 1&c.qcow2").unwrap();
    let copies = CloudCopies::default();
    let copy = copies.begin("Router", file.size()).unwrap();
    assert_eq!(copies.view()["copy"]["state"], "copying");

    assert!(copy.carry(file, edge(&kept, r#"{"upload_id":"upl_1"}"#, 200)));

    assert_eq!(std::fs::read(&kept).unwrap(), image);
    assert_eq!(
        copies.view(),
        json!({ "copy": {
            "name": "Router", "size": 700_000, "sent": 700_000,
            "state": "stored", "upload_id": "upl_1", "error": null,
        }})
    );
    let asked = cloud.asked();
    assert_eq!(
        asked[0],
        "GET /cloud/api/files/content?path=Images%2Fa+b%0D%0AX%3A+1%26c.qcow2 HTTP/1.1"
    );
    assert!(asked.contains(&"X-Losos-Cloud-User: anna".to_string()));
    assert_eq!(asked.len(), 5, "the path may not add a header: {asked:?}");
}

#[test]
fn a_file_that_ends_early_never_looks_whole_to_the_edge() {
    let dir = assert_fs::TempDir::new().unwrap();
    let kept = dir.path().join("kept");
    let (_cloud, stream) = Cloud::answering("200 OK", 900_000, Cloud::image(300_000));
    let file = CloudFile::ask(stream, "anna", "disk.qcow2").unwrap();
    let copies = CloudCopies::default();
    let copy = copies.begin("Router", file.size()).unwrap();

    assert!(!copy.carry(file, edge(&kept, "{}", 200)));

    assert!(!kept.exists());
    assert_eq!(copies.view()["copy"]["state"], "failed");
}

#[test]
fn a_copy_called_off_is_broken_off_and_frees_the_place() {
    let dir = assert_fs::TempDir::new().unwrap();
    let kept = dir.path().join("kept");
    let image = Cloud::image(600_000);
    let (_cloud, stream) = Cloud::answering("200 OK", image.len(), image);
    let file = CloudFile::ask(stream, "anna", "disk.qcow2").unwrap();
    let copies = CloudCopies::default();
    let copy = copies.begin("Router", file.size()).unwrap();
    assert_eq!(copies.begin("Second", 9).err().unwrap().status, 409);

    copies.stop();

    assert_eq!(copies.view(), json!({ "copy": null }));
    assert!(copies.begin("Second", 9).is_ok());
    assert!(!copy.carry(file, edge(&kept, r#"{"upload_id":"upl_1"}"#, 200)));
    assert!(!kept.exists());
    assert_eq!(copies.view()["copy"]["name"], "Second");
}

#[test]
fn the_edges_refusal_keeps_its_words() {
    let dir = assert_fs::TempDir::new().unwrap();
    let image = Cloud::image(1000);
    let (_cloud, stream) = Cloud::answering("200 OK", image.len(), image);
    let file = CloudFile::ask(stream, "anna", "disk.qcow2").unwrap();
    let copies = CloudCopies::default();
    let copy = copies.begin("Router", file.size()).unwrap();
    let pipe = edge(&dir.path().join("kept"), "the disk is over 512 GiB", 413);
    assert!(!copy.carry(file, pipe));
    assert_eq!(copies.view()["copy"]["error"], "the disk is over 512 GiB");
}

#[test]
fn a_file_that_is_gone_or_no_image_is_refused_before_the_edge_is_asked() {
    assert_eq!(Cloud::refusal("404 Not Found", b"{}").status, 400);
    assert_eq!(Cloud::refusal("409 Conflict", b"{}").status, 400);
    assert_eq!(Cloud::refusal("200 OK", b"PK\x03\x04 a zip").status, 415);
    assert_eq!(Cloud::refusal("200 OK", b"QF").status, 415);
}

#[test]
fn an_answer_that_is_the_edges_own_trouble_is_a_502() {
    let answer = |status| Answer {
        status,
        body: r#"{"error":"why"}"#.to_string(),
    };
    assert!(answer(200).stored().is_ok());
    assert_eq!(answer(404).stored().unwrap_err().status, 400);
    assert_eq!(answer(415).stored().unwrap_err().message, "why");
    assert_eq!(answer(500).stored().unwrap_err().status, 502);
}
