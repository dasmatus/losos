//! Following a container's log as it grows.

use super::super::beneath::Beneath;
use super::Tail;
use losos_ci_core::runner::lines::Lines;
use losos_ci_core::runner::podman::Podman;
use std::io::Read;
use std::io::Seek;
use std::io::SeekFrom;
use std::path::PathBuf;

impl Tail {
    pub(super) fn new(jail: Beneath, path: PathBuf) -> Tail {
        Tail {
            jail,
            path,
            at: 0,
            lines: Lines::default(),
        }
    }

    pub(super) fn read(&mut self, out: &mut dyn FnMut(&str)) {
        let Ok(mut f) = self.jail.file(&self.path) else {
            return;
        };
        if f.seek(SeekFrom::Start(self.at)).is_err() {
            return;
        }
        let mut buf = Vec::new();
        if f.read_to_end(&mut buf).is_err() {
            return;
        }
        self.at += buf.len() as u64;
        self.lines.push(&String::from_utf8_lossy(&buf), out);
    }

    pub(super) fn flush(&mut self, out: &mut dyn FnMut(&str)) {
        self.lines.flush(out);
    }

    /// The text of a k8s-file log since the last call, as lines.
    pub(super) fn read_k8s(&mut self, partial: &mut String, out: &mut dyn FnMut(&str)) {
        let mut raw = Vec::new();
        self.read(&mut |l| raw.push(l.to_string()));
        Podman::k8s_lines(&raw.join("\n"), partial, out);
    }
}
