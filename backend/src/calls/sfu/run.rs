//! The loop itself: wait for a command, a datagram or a timer, and let
//! every member's connection act on it.

use super::super::admit::Book;
use super::super::rings::Rings;
use super::listen::Listener;
use super::socket::Socket;
use super::{Command, Config, Sfu};
use std::time::Instant;
use str0m::Input;
use tokio::sync::mpsc;

impl Config {
    /// Run the loop until every command sender is dropped.
    pub async fn run(self, mut commands: mpsc::Receiver<Command>) {
        let mut listener = Listener::new();
        let (server_name, media, relay, tap) = self.into_parts();
        for media in media {
            listener.udp(media);
        }
        if let Some((link, incoming)) = relay {
            listener.relay(&link, incoming);
        }
        let (sockets, mut datagrams, _queue) = listener.into_parts();
        let addrs = sockets.iter().map(Socket::offered).collect();
        let mut sfu = Sfu {
            calls: Book::on(&server_name),
            clients: Vec::new(),
            sockets,
            addrs,
            tap,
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
                Some(datagram) = Listener::next(&mut datagrams) => sfu.datagram(&datagram),
                () = sleep => {}
            }
            let now = Instant::now();
            for client in &mut sfu.clients {
                client.input(Input::Timeout(now));
            }
        }
    }
}
