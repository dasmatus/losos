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
mod tests {
    use super::*;

    #[test]
    fn video_is_ivf_and_audio_is_length_prefixed() {
        let dir = std::env::temp_dir().join(format!("losos-tap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut tap = Tap::new(dir.clone()).unwrap();
        tap.record(3, "1", Kind::Video, 9000, b"frame-one");
        tap.record(3, "1", Kind::Video, 12000, b"two");
        tap.record(3, "0", Kind::Audio, 960, b"opus");

        let v = std::fs::read(dir.join("video-p3-1.ivf")).unwrap();
        assert_eq!(&v[0..4], b"DKIF");
        assert_eq!(&v[8..12], b"VP80");
        assert_eq!(v.len(), 32 + 12 + 9 + 12 + 3);
        assert_eq!(u32::from_le_bytes(v[32..36].try_into().unwrap()), 9);
        assert_eq!(u64::from_le_bytes(v[36..44].try_into().unwrap()), 9000);
        assert_eq!(&v[44..53], b"frame-one");

        let a = std::fs::read(dir.join("audio-p3-0.bin")).unwrap();
        assert_eq!(a, [4, 0, 0, 0, b'o', b'p', b'u', b's']);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_stream_stops_at_its_cap_and_names_stay_in_the_dir() {
        let dir = std::env::temp_dir().join(format!("losos-tap-cap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut tap = Tap::new(dir.clone()).unwrap();
        for i in 0..Caps::frames_per_stream() + 10 {
            tap.record(1, "../x", Kind::Audio, u64::from(i), b"a");
        }
        let a = std::fs::read(dir.join("audio-p1-x.bin")).unwrap();
        assert_eq!(
            u32::try_from(a.len()).unwrap(),
            Caps::frames_per_stream() * 5
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
