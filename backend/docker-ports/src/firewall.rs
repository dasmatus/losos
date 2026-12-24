//! The box's firewall: one chain of its own, which `nixos-fw` sends the
//! LAN's packets through (`modules/docker/ports.nix`).

use crate::port::{Port, Ports};
use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::process::{Command, Stdio};

/// What the chain holds, once it is known.
#[derive(Debug, Default)]
pub(crate) struct Firewall(Option<Ports>);

impl Firewall {
    /// Makes the chain open exactly `ports`.
    pub(crate) fn open(&mut self, ports: &Ports) -> io::Result<()> {
        if self.0.as_ref() == Some(ports) {
            return Ok(());
        }
        Self::load(&Self::rules(ports))?;
        let before = self.0.replace(ports.clone()).unwrap_or_default();
        Self::say("opened", ports.0.difference(&before.0));
        Self::say("closed", before.0.difference(&ports.0));
        Ok(())
    }

    fn say<'port>(what: &str, ports: impl Iterator<Item = &'port Port>) {
        let mut names = ports.map(Port::to_string);
        let first: Vec<String> = names.by_ref().take(20).collect();
        if !first.is_empty() {
            let more = names.count();
            eprintln!("{what} for the LAN: {} and {more} more", first.join(" "));
        }
    }

    /// The whole chain in one step: naming it empties it first. It accepts by
    /// itself: NixOS cannot reload a firewall while a rule here still points
    /// at one of its chains, and leaves the box with no firewall at all.
    fn rules(ports: &Ports) -> String {
        let mut text = String::from("*filter\n:losos-docker-ports - [0:0]\n");
        for Port { protocol, number } in &ports.0 {
            let name = protocol.name();
            let _ = writeln!(
                text,
                "-A losos-docker-ports -p {name} --dport {number} -j ACCEPT"
            );
        }
        text + "COMMIT\n"
    }

    fn load(rules: &str) -> io::Result<()> {
        let mut restore = Command::new("iptables-restore")
            .args(["--noflush", "--wait"])
            .stdin(Stdio::piped())
            .spawn()?;
        // Dropped at the end of the statement, which is the end of input.
        let given = restore
            .stdin
            .take()
            .map(|mut input| input.write_all(rules.as_bytes()));
        let status = restore.wait()?;
        given.transpose()?;
        if status.success() {
            return Ok(());
        }
        Err(io::Error::other(format!("iptables-restore: {status}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chain_is_replaced_whole() {
        let ports = Ports::parse("udp/53 tcp/8080").unwrap();
        assert_eq!(
            Firewall::rules(&ports),
            "*filter\n:losos-docker-ports - [0:0]\n\
             -A losos-docker-ports -p tcp --dport 8080 -j ACCEPT\n\
             -A losos-docker-ports -p udp --dport 53 -j ACCEPT\n\
             COMMIT\n"
        );
    }
}
