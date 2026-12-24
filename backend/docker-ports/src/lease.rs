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
mod tests {
    use super::*;
    use std::io::Write as _;

    /// What was held after `sent`, and what is left once the plugin is gone.
    struct Told(Option<String>, bool);

    impl Told {
        fn by(sent: &str) -> Self {
            let leases = Leases::default();
            let (mut plugin, gate) = UnixStream::pair().unwrap();
            std::thread::scope(|scope| {
                let following = scope.spawn(|| leases.follow("mesh", gate));
                plugin.write_all(sent.as_bytes()).unwrap();
                let mut held = None;
                for _ in 0..100 {
                    held = leases.asked().get("mesh").map(ToString::to_string);
                    if held.is_some() || following.is_finished() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                drop(plugin);
                let _ = following.join().unwrap();
                Self(held, leases.asked().is_empty())
            })
        }
    }

    #[test]
    fn ports_go_back_when_the_plugin_goes() {
        let Told(held, returned) = Told::by("tcp/8080\n");
        assert_eq!(held.as_deref(), Some("tcp/8080"));
        assert!(returned);
    }

    #[test]
    fn a_wide_range_of_ports_is_held_whole() {
        let range: Vec<String> = (10_000..20_000).map(|port| format!("udp/{port}")).collect();
        let range = range.join(" ");
        let Told(held, _) = Told::by(&format!("{range}\n"));
        assert_eq!(held, Some(range));
    }

    #[test]
    fn a_plugin_that_talks_nonsense_holds_nothing() {
        for sent in ["tcp/80 -j ACCEPT\n".to_owned(), "tcp/80 ".repeat(2000)] {
            let Told(held, returned) = Told::by(&sent);
            assert_eq!(held, None);
            assert!(returned);
        }
    }
}
