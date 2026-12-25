//! Finding the loopback addresses that T3 Code tells an agent about.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

/// Reads bytes on their way to the agent for `127.0.0.1:PORT`, `localhost:PORT`
/// and `[::1]:PORT`, also when an address is cut in two. A port it finds is
/// only a hint: the caller asks who listens there.
#[derive(Debug, Default)]
pub struct PortScan {
    tail: Vec<u8>,
}

impl PortScan {
    /// The ports in `bytes`, and in what the last call ended with.
    pub fn read(&mut self, bytes: &[u8]) -> BTreeSet<u16> {
        self.scan(bytes, false)
    }

    /// The ports in one whole text.
    #[must_use]
    pub fn whole(text: &str) -> BTreeSet<u16> {
        Self::default().scan(text.as_bytes(), true)
    }

    fn scan(&mut self, bytes: &[u8], end: bool) -> BTreeSet<u16> {
        self.tail.extend_from_slice(bytes);
        let text = &self.tail;
        let mut ports = BTreeSet::new();
        // An address may still begin in the last 16 bytes.
        let mut keep = text.len().saturating_sub(16);
        for at in 0..text.len() {
            let Some(length) = Self::host(&text[at..]) else {
                continue;
            };
            let digits = text[at + length..]
                .iter()
                .take(6)
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            let whole = at + length + digits < text.len() || end;
            if whole {
                ports.extend(Self::port(&text[at + length..at + length + digits]));
            } else {
                keep = keep.min(at);
            }
        }
        self.tail.drain(..keep);
        ports
    }

    fn host(text: &[u8]) -> Option<usize> {
        let hosts: [&[u8]; 3] = [b"127.0.0.1:", b"localhost:", b"[::1]:"];
        hosts
            .iter()
            .find(|host| text.starts_with(host))
            .map(|host| host.len())
    }

    fn port(digits: &[u8]) -> Option<u16> {
        let port = core::str::from_utf8(digits).ok()?.parse().ok()?;
        (port != 0).then_some(port)
    }
}
