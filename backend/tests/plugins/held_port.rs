//! A port of its own for each daemon under test.

use std::net::{TcpListener, UdpSocket};

/// A free TCP port. The UDP port of the same number is held as long as this
/// lives, so no test beside this one is given it before lososd binds it, and
/// none talks to another test's daemon. A stand-in server takes its port here
/// too, or it can land on one that a daemon is about to bind.
pub(super) struct HeldPort {
    marker: UdpSocket,
}

impl HeldPort {
    pub(super) fn new() -> Self {
        loop {
            let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let port = listener.local_addr().unwrap().port();
            if let Ok(marker) = UdpSocket::bind(("127.0.0.1", port)) {
                return Self { marker };
            }
        }
    }

    pub(super) fn number(&self) -> u16 {
        self.marker.local_addr().unwrap().port()
    }
}
