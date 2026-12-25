//! Ports for the edge under test to bind.

use std::hash::{BuildHasher, RandomState};
use std::net::{Ipv4Addr, SocketAddr};
use tokio::net::TcpListener;

/// A free port on a random loopback address. On 127.0.0.1 a test running
/// beside this one could be handed the same port before the edge binds it.
pub(crate) async fn free_port() -> SocketAddr {
    let [third, fourth, ..] = RandomState::new().hash_one(()).to_be_bytes();
    let host = Ipv4Addr::new(127, 1, third, fourth);
    let listener = TcpListener::bind((host, 0)).await.unwrap();
    listener.local_addr().unwrap()
}
