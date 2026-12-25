//! What the SFU forwarded, written down for a test to inspect.
//!
//! Off unless `losos-calls --tap DIR` is given, which only the VM test does.
//! It writes each video stream as an IVF file (`video-p<pid>-<mid>.ivf`,
//! the container `ffmpeg` and `vpxdec` read) and each audio stream as
//! length-prefixed frames (`audio-p<pid>-<mid>.bin`), exactly the bytes
//! str0m handed the SFU. Since the browsers encrypt every frame before it
//! leaves them, these files are what an SFU operator could see: a decoder
//! must fail on them.

use super::admit::ParticipantId;
use losos_calls_core::tap::Caps;
pub use losos_calls_core::tap::Kind;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

struct Stream {
    out: BufWriter<File>,
    frames: u32,
}

pub struct Tap {
    dir: PathBuf,
    streams: HashMap<(ParticipantId, String), Stream>,
}

impl Tap {
    /// # Errors
    /// When `dir` cannot be created.
    pub fn new(dir: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(&dir)?;
        Ok(Tap {
            dir,
            streams: HashMap::new(),
        })
    }

    /// One frame from `pid`'s stream `mid`, at RTP time `pts`.
    pub fn record(&mut self, pid: ParticipantId, mid: &str, kind: Kind, pts: u64, frame: &[u8]) {
        let key = (pid, mid.to_owned());
        if !self.streams.contains_key(&key) {
            if self.streams.len() >= Caps::streams() {
                return;
            }
            match self.open(pid, mid, kind) {
                Ok(s) => {
                    self.streams.insert(key.clone(), s);
                }
                Err(e) => {
                    tracing::warn!("tap: cannot open a file for p{pid} {mid}: {e}");
                    return;
                }
            }
        }
        let Some(s) = self.streams.get_mut(&key) else {
            return;
        };
        if s.frames >= Caps::frames_per_stream() {
            return;
        }
        let res = s
            .out
            .write_all(&kind.before(pts, frame))
            .and_then(|()| s.out.write_all(frame));
        s.frames += 1;
        if let Err(e) = res.and_then(|()| s.out.flush()) {
            tracing::warn!("tap: write failed: {e}");
        }
    }

    fn open(&self, pid: ParticipantId, mid: &str, kind: Kind) -> std::io::Result<Stream> {
        let file = File::create(self.dir.join(kind.file_name(pid, mid)))?;
        let mut out = BufWriter::new(file);
        out.write_all(&kind.header())?;
        Ok(Stream { out, frames: 0 })
    }
}

#[cfg(test)]
mod tests;
