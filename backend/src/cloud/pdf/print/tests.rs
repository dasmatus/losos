use super::Maker;
use crate::cloud::pdf::PdfError;
use std::io::{Read, Write};
use std::os::unix::net::UnixListener;

/// A maker that answers `answer` to whatever it is sent.
fn maker(answer: &'static [u8]) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pdf.sock");
    let listener = UnixListener::bind(&path).unwrap();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut got = Vec::new();
        stream.read_to_end(&mut got).unwrap();
        stream.write_all(answer).unwrap();
    });
    (dir, path)
}

#[test]
fn a_pdf_comes_back() {
    let (_dir, path) = maker(b"%PDF-1.7 ...");
    assert_eq!(
        Maker { socket: &path }.pdf(b"<p>x</p>").unwrap(),
        b"%PDF-1.7 ..."
    );
}

#[test]
fn anything_else_is_a_failure_and_no_maker_is_unavailable() {
    let (dir, path) = maker(b"Traceback");
    assert!(matches!(
        Maker { socket: &path }.pdf(b"x"),
        Err(PdfError::Failed(_))
    ));
    let none = dir.path().join("none.sock");
    assert!(matches!(
        Maker { socket: &none }.pdf(b"x"),
        Err(PdfError::Unavailable)
    ));
}
