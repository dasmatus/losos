//! Podcast mode's rules: which address a call is streamed to, and how
//! ffmpeg is told to send it there. `backend/src/calls/stream.rs` runs it.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use core::time::Duration;

use serde::Deserialize;

mod asked;
mod backlog;
mod said;

pub use asked::Asked;
pub use backlog::Backlog;
pub use said::Said;

/// How much and how long a stream may take.
pub struct Limits;

impl Limits {
    /// One chunk of half a second at the bitrate the page records at fits in
    /// a fraction of this; the first chunk carries the `WebM` header too.
    #[must_use]
    pub const fn chunk() -> usize {
        4 * 1024 * 1024
    }

    /// How far ffmpeg may fall behind the page, about three minutes of the
    /// page's recording, before the stream is given up.
    #[must_use]
    pub const fn backlog() -> usize {
        64 * 1024 * 1024
    }

    /// The page says where to stream within this.
    #[must_use]
    pub const fn hello_within() -> Duration {
        Duration::from_secs(15)
    }

    /// ffmpeg gets this long to flush and close the RTMP connection.
    #[must_use]
    pub const fn flush_within() -> Duration {
        Duration::from_secs(10)
    }
}

/// The page's first message.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Hello {
    pub call: String,
    pub pid: u64,
    pub rtmp: String,
}

/// An RTMP address. It carries the stream key, so it stays out of the logs.
pub struct Rtmp;

impl Rtmp {
    /// An address ffmpeg is allowed to send to: `rtmp://` or `rtmps://`, a
    /// host, a path, nothing ffmpeg would read as an option or a second URL.
    #[must_use]
    pub fn valid(url: &str) -> bool {
        let Some(rest) = url
            .strip_prefix("rtmp://")
            .or_else(|| url.strip_prefix("rtmps://"))
        else {
            return false;
        };
        let Some((host, path)) = rest.split_once('/') else {
            return false;
        };
        url.len() <= 1024
            && !host.is_empty()
            && !path.is_empty()
            && url.bytes().all(|byte| byte.is_ascii_graphic())
            && !url.contains('|')
    }

    /// The ffmpeg command line: `WebM` from stdin, FLV to `rtmp`.
    #[must_use]
    pub fn ffmpeg_args(rtmp: &str) -> Vec<String> {
        [
            "-hide_banner",
            "-loglevel",
            "error",
            "-nostdin",
            "-fflags",
            "+genpts",
            "-thread_queue_size",
            "512",
            // The page's WebM names its tracks in its header; a second of it is
            // enough to start, where ffmpeg's default waits for 5 MB.
            "-probesize",
            "500000",
            "-analyzeduration",
            "1000000",
            "-i",
            "pipe:0",
            "-map",
            "0:v:0",
            "-map",
            "0:a:0?",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-tune",
            "zerolatency",
            "-pix_fmt",
            "yuv420p",
            "-r",
            "30",
            "-g",
            "60",
            "-b:v",
            "2500k",
            "-maxrate",
            "2500k",
            "-bufsize",
            "5000k",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
            "-ar",
            "44100",
            "-ac",
            "2",
            "-f",
            "flv",
        ]
        .into_iter()
        .map(String::from)
        .chain([rtmp.to_owned()])
        .collect()
    }

    /// `line` with every copy of `secret` cut out.
    #[must_use]
    pub fn redact(line: &str, secret: &str) -> String {
        line.replace(secret, "<address>")
    }
}

#[cfg(test)]
mod tests;
