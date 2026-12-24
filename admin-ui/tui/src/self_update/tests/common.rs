use std::sync::{Arc, Mutex};

use crate::commands::Io;
use crate::keychain::MemoryKeychain;
use crate::self_update::key::ReleaseKey;
use crate::self_update::release::{Asset, Machine, Release};

#[derive(Clone, Default)]
pub(super) struct Out(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Out {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Out {
    pub(super) fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

pub(super) fn io() -> (Io, Out) {
    let out = Out::default();
    let io = Io {
        out: Box::new(out.clone()),
        err: Box::new(std::io::sink()),
        stdin: Box::new(std::io::empty()),
        env: std::collections::HashMap::new(),
        keychain: Arc::new(MemoryKeychain::new()),
        stdin_tty: false,
        stdout_tty: false,
        stderr_tty: false,
    };
    (io, out)
}

pub(super) fn sample_release(tag: &str, names: &[&str]) -> Release {
    Release {
        tag_name: tag.to_string(),
        assets: names
            .iter()
            .map(|name| Asset {
                name: (*name).to_string(),
                browser_download_url: format!("https://example.test/{name}"),
            })
            .collect(),
    }
}

pub(super) fn machine(key: Option<ReleaseKey>) -> Machine {
    Machine {
        os: "linux".into(),
        arch: "x86_64".into(),
        key,
    }
}
