//! The cloud's side of the PDF maker: the page goes in on a socket of
//! `losos-office-pdf` (`WeasyPrint`, one run per connection, with no network
//! and none of the cloud's files), and the PDF comes back on it.

use super::PdfError;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// The maker, by the socket it answers on.
pub(super) struct Maker<'a> {
    pub(super) socket: &'a Path,
}

impl Maker<'_> {
    /// `html` as a PDF. Waits two minutes at most and takes 128 MiB at
    /// most; anything but a PDF is a failure.
    pub(super) fn pdf(&self, html: &[u8]) -> Result<Vec<u8>, PdfError> {
        let failed = |error: std::io::Error| PdfError::Failed(error.to_string());
        let mut stream = UnixStream::connect(self.socket).map_err(|_| PdfError::Unavailable)?;
        stream
            .set_write_timeout(Some(Duration::from_secs(30)))
            .map_err(failed)?;
        stream
            .set_read_timeout(Some(Duration::from_secs(120)))
            .map_err(failed)?;
        stream.write_all(html).map_err(failed)?;
        stream.shutdown(std::net::Shutdown::Write).map_err(failed)?;
        let mut out = Vec::new();
        stream
            .take((128 << 20) + 1)
            .read_to_end(&mut out)
            .map_err(failed)?;
        if out.len() > 128 << 20 {
            return Err(PdfError::Failed("the PDF is over 128 MiB".to_string()));
        }
        if !out.starts_with(b"%PDF-") {
            return Err(PdfError::Failed("the maker gave no PDF".to_string()));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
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
}
