//! The cloud's side of the PDF maker: the page goes in on a socket of
//! `losos-office-pdf` (`WeasyPrint`, one run per connection, with no network
//! and none of the cloud's files), and the PDF comes back on it.

use super::PdfError;
use losos_cloud_core::pdf::Made;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// The maker, by the socket it answers on.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Maker<'a> {
    socket: &'a Path,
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
            .take(Made::limit() + 1)
            .read_to_end(&mut out)
            .map_err(failed)?;
        Made::check(&out).map_err(|why| PdfError::Failed(why.to_string()))?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests;
