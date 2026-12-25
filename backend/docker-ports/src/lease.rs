//! What each account's plugin asks for. A lease lasts as long as the
//! connection it came over and as long as the plugin keeps talking.

use crate::port::Ports;
use std::collections::BTreeMap;
use std::io::{self, BufRead as _, BufReader, Read as _};
use std::os::unix::net::UnixStream;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

#[derive(Debug, Default)]
pub(crate) struct Leases(Mutex<BTreeMap<String, Ports>>);

impl Leases {
    fn all(&self) -> MutexGuard<'_, BTreeMap<String, Ports>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn asked(&self) -> BTreeMap<String, Ports> {
        self.all().clone()
    }

    /// Follows one plugin until it goes, then gives its ports back.
    pub(crate) fn follow(&self, account: &str, stream: UnixStream) -> io::Result<()> {
        // The plugin says its ports every two seconds.
        stream.set_read_timeout(Some(Duration::from_secs(30)))?;
        let mut lines = BufReader::new(stream);
        let ended = self.listen(account, &mut lines);
        self.all().remove(account);
        ended
    }

    fn listen(&self, account: &str, lines: &mut BufReader<UnixStream>) -> io::Result<()> {
        loop {
            let mut line = String::new();
            // Every port there is, in both protocols, takes 1.3 MB.
            lines.by_ref().take(2 << 20).read_line(&mut line)?;
            if line.is_empty() {
                return Ok(());
            }
            let ports = line.strip_suffix('\n').and_then(Ports::parse);
            let ports = ports.ok_or_else(|| io::Error::other("not a list of ports"))?;
            self.all().insert(account.to_owned(), ports);
        }
    }
}

#[cfg(test)]
mod tests;
