//! The half on the box, as root. It believes a plugin only so far: a port
//! opens when that account's own Docker, and nobody else, listens on it.

use crate::firewall::Firewall;
use crate::lease::Leases;
use crate::port::Ports;
use crate::sockets::Sockets;
use std::collections::BTreeMap;
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub(crate) struct Gate {
    /// A folder per account, which only root and its Docker enter.
    run: PathBuf,
    accounts: Vec<String>,
    leases: Arc<Leases>,
}

impl Gate {
    pub(crate) fn on_the_box(accounts: Vec<String>) -> Self {
        Self {
            run: "/run/losos-docker-ports".into(),
            accounts,
            leases: Arc::default(),
        }
    }

    pub(crate) fn run(self) -> io::Result<()> {
        let owners = Self::owners(&std::fs::read_to_string("/etc/passwd")?, &self.accounts);
        for account in &self.accounts {
            self.admit(account)?;
        }
        let mut firewall = Firewall::default();
        loop {
            let sockets = Sockets::read(Path::new("/proc/net"))?;
            let ports = Self::allowed(&self.leases.asked(), &owners, &sockets);
            // A gate that cannot close a port ends: its unit empties the chain
            // and starts it again.
            firewall.open(&ports)?;
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    /// A socket for one account's plugin, one connection at a time.
    fn admit(&self, account: &str) -> io::Result<()> {
        let path = self.run.join(account).join("gate.sock");
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path)?;
        // The folder hands its group, the Docker's, down to the socket.
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o660))?;
        let (leases, account) = (Arc::clone(&self.leases), account.to_owned());
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if let Err(error) = leases.follow(&account, stream) {
                    eprintln!("{account}'s plugin is gone: {error}");
                }
            }
        });
        Ok(())
    }

    /// The user each account's Docker runs as.
    fn owners(passwd: &str, accounts: &[String]) -> BTreeMap<String, u32> {
        let users = passwd.lines().filter_map(|line| {
            let mut words = line.split(':');
            let account = words.next()?.strip_prefix("docker-")?.to_owned();
            Some((account, words.nth(1)?.parse().ok()?))
        });
        users
            .filter(|(account, _)| accounts.contains(account))
            .collect()
    }

    fn allowed(
        asked: &BTreeMap<String, Ports>,
        owners: &BTreeMap<String, u32>,
        sockets: &Sockets,
    ) -> Ports {
        let theirs = asked.iter().filter_map(|(account, ports)| {
            let owner = *owners.get(account)?;
            Some(ports.iter().filter(move |port| sockets.only(*port, owner)))
        });
        theirs.flatten().collect()
    }
}

#[cfg(test)]
mod tests;
