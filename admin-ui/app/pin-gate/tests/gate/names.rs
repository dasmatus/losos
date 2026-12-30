//! A computer whose own resolver knows no `.local` name: the gate finds the
//! box through the lookup the app gave it, and holds it to its pin there.

use std::io;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::fixture::{through_gate, Authority, Box};
use losos_pin_gate::{Gate, Names, Trust};
use sha2::{Digest, Sha256};

/// Answers for one box, at the address it has now, and counts the asking.
struct Network {
    at: Mutex<SocketAddr>,
    asked: AtomicUsize,
}

impl Network {
    fn new() -> Arc<Network> {
        Arc::new(Network {
            at: Mutex::new(([127, 0, 0, 1], 0).into()),
            asked: AtomicUsize::new(0),
        })
    }
}

impl Names for Network {
    fn addresses(&self, host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        if host != "tidy-losos.local" {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such name"));
        }
        let mut at = *self.at.lock().unwrap();
        at.set_port(port);
        Ok(vec![at])
    }
}

fn pin(certificate: &[u8]) -> Trust {
    let hex = Sha256::digest(certificate)
        .iter()
        .fold(String::new(), |text, byte| text + &format!("{byte:02x}"));
    Trust::Pinned(hex)
}

#[tokio::test]
async fn a_box_only_the_app_can_find_opens_and_is_asked_for_once() {
    let authority = Authority::new();
    let the_box = Box::start(authority.first(), "first").await;
    let network = Network::new();
    let gate = Gate::start(None, network.clone()).await.unwrap();
    let leaf = gate
        .hold("tidy-losos.local", pin(authority.first().0.as_ref()))
        .unwrap();
    for _ in 0..3 {
        let answer = through_gate(&gate, "tidy-losos.local", the_box.port(), &leaf).await;
        assert!(answer.ends_with("first"), "{answer}");
    }
    assert_eq!(network.asked.load(Ordering::SeqCst), 1);

    // Another machine at the kept address: refused, and looked for again.
    the_box.swap(authority.second(), "second");
    let refused = through_gate(&gate, "tidy-losos.local", the_box.port(), &leaf).await;
    assert!(refused.starts_with("HTTP/1.1 502"), "{refused}");
    assert_eq!(network.asked.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_box_that_moved_is_found_at_its_new_address() {
    let authority = Authority::new();
    let the_box = Box::start(authority.first(), "first").await;
    let network = Network::new();
    let gate = Gate::start(None, network.clone()).await.unwrap();
    let leaf = gate
        .hold("tidy-losos.local", pin(authority.first().0.as_ref()))
        .unwrap();
    *network.at.lock().unwrap() = ([127, 0, 0, 9], 0).into();
    let missed = through_gate(&gate, "tidy-losos.local", the_box.port(), &leaf).await;
    assert!(missed.starts_with("HTTP/1.1 502"), "{missed}");
    *network.at.lock().unwrap() = ([127, 0, 0, 1], 0).into();
    let answer = through_gate(&gate, "tidy-losos.local", the_box.port(), &leaf).await;
    assert!(answer.ends_with("first"), "{answer}");
}

#[tokio::test]
async fn a_name_nobody_knows_is_a_bad_gateway() {
    let gate = Gate::start(None, Network::new()).await.unwrap();
    let leaf = gate.hold("gone-losos.local", Trust::Public).unwrap();
    let answer = through_gate(&gate, "gone-losos.local", 443, &leaf).await;
    assert!(answer.starts_with("HTTP/1.1 502"), "{answer}");
}
