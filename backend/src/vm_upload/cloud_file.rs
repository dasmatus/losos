//! A disk image read out of LosOS Cloud, as the person who picked it.
//!
//! LosOS Cloud believes the person a request names because only root and
//! nginx can open its socket (`modules/cloud.nix`), and it looks the path up
//! among that person's own files.

use crate::market::Refused;
use anyhow::Context;
use std::io::{BufRead, BufReader, Chain, Cursor, Read, Take, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

/// An open image: its size, and the bytes still to be read.
pub(crate) struct CloudFile {
    size: u64,
    body: Chain<Cursor<[u8; 4]>, Take<BufReader<UnixStream>>>,
}

impl CloudFile {
    /// LosOS Cloud's socket.
    fn socket() -> PathBuf {
        std::env::var_os("LOSOS_CLOUD_SOCKET")
            .filter(|path| !path.is_empty())
            .map_or_else(|| "/run/losos-cloud/http.sock".into(), PathBuf::from)
    }

    /// Open `path` among `login`'s files. A file that is not there, or is no
    /// QCOW2, is a [`Refused`] in words for the page.
    pub(crate) fn open(login: &str, path: &str) -> anyhow::Result<Self> {
        let socket = Self::socket();
        let stream = UnixStream::connect(&socket)
            .with_context(|| format!("connecting to LosOS Cloud at {}", socket.display()))?;
        Self::ask(stream, login, path)
    }

    pub(super) fn ask(mut stream: UnixStream, login: &str, path: &str) -> anyhow::Result<Self> {
        if login.chars().any(char::is_control) {
            anyhow::bail!("a sign-in name with a control character");
        }
        stream.set_read_timeout(Some(Duration::from_mins(1)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("path", path)
            .finish();
        let request = format!(
            "GET /cloud/api/files/content?{query} HTTP/1.1\r\n\
             Host: localhost\r\n\
             X-Losos-Cloud-User: {login}\r\n\
             Accept-Encoding: identity\r\n\
             Connection: close\r\n\r\n"
        );
        stream
            .write_all(request.as_bytes())
            .context("asking LosOS Cloud for the image")?;
        let mut reader = BufReader::new(stream);
        let size = Self::head(&mut reader)?;
        let mut magic = [0; 4];
        if size < 4 {
            return Err(Self::not_an_image());
        }
        reader
            .read_exact(&mut magic)
            .context("reading the image from LosOS Cloud")?;
        if &magic != b"QFI\xfb" {
            return Err(Self::not_an_image());
        }
        Ok(Self {
            size,
            body: Cursor::new(magic).chain(reader.take(size - 4)),
        })
    }

    /// The answer's status and headers: the file's size, or why there is
    /// none.
    fn head(reader: &mut BufReader<UnixStream>) -> anyhow::Result<u64> {
        let mut head = reader.by_ref().take(16 * 1024);
        let mut line = String::new();
        head.read_line(&mut line)
            .context("reading LosOS Cloud's answer")?;
        let status = line
            .split(' ')
            .nth(1)
            .and_then(|code| code.parse::<u16>().ok())
            .context("LosOS Cloud's answer is not HTTP")?;
        match status {
            200 => {}
            400 | 404 | 409 => {
                return Err(Refused {
                    status: 400,
                    message: "that file is not in LosOS Cloud any more".to_string(),
                }
                .into())
            }
            other => anyhow::bail!("LosOS Cloud answered {other} for the image"),
        }
        let mut size = None;
        loop {
            line.clear();
            head.read_line(&mut line)
                .context("reading LosOS Cloud's answer")?;
            if !line.ends_with('\n') {
                anyhow::bail!("LosOS Cloud's answer has no end to its headers");
            }
            let Some((name, value)) = line.split_once(':') else {
                break;
            };
            if name.eq_ignore_ascii_case("content-length") {
                size = value.trim().parse().ok();
            }
        }
        size.context("LosOS Cloud did not say how long the image is")
    }

    fn not_an_image() -> anyhow::Error {
        Refused {
            status: 415,
            message: "that file is not a QCOW2 disk image".to_string(),
        }
        .into()
    }

    /// The image's length in bytes.
    pub(crate) fn size(&self) -> u64 {
        self.size
    }
}

impl Read for CloudFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.body.read(buf)
    }
}
