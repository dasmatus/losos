//! The loop itself: wait for a command, a datagram or a timer, and let
//! every member's connection act on it.

use super::super::admit::Book;
use super::super::rings::Rings;
use super::listen::Listener;
use super::{Command, Config, Sfu};
use std::time::Instant;
use str0m::Input;
use tokio::sync::mpsc;

impl Config {
    /// Run the loop until every command sender is dropped.
    pub async fn run(self, mut commands: mpsc::Receiver<Command>) {
        let mut listener = Listener::new();
        for media in self.sockets {
            listener.udp(media);
        }
        if let Some((link, incoming)) = self.relay {
            listener.relay(&link, incoming);
        }
        let mut datagrams = listener.datagrams;
        let addrs = listener.sockets.iter().map(|one| one.offered).collect();
        let mut sfu = Sfu {
            calls: Book::on(&self.server_name),
            clients: Vec::new(),
            sockets: listener.sockets,
            addrs,
            tap: self.tap,
            next_pid: 1,
            rings: Rings::default(),
        };

        loop {
            let timeout = sfu.drive();
            let sleep = tokio::time::sleep_until(tokio::time::Instant::from_std(timeout));
            tokio::select! {
                command = commands.recv() => match command {
                    Some(command) => sfu.command(command),
                    None => return,
                },
                Some(datagram) = datagrams.recv() => sfu.datagram(&datagram),
                () = sleep => {}
            }
            let now = Instant::now();
            for client in &mut sfu.clients {
                client.input(Input::Timeout(now));
            }
        }
    }
}
