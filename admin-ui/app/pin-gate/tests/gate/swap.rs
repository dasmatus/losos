//! The finding this gate answers: after the app's check, the web view's
//! own connection took a certificate another authority the computer trusts
//! vouched for. Here the box swaps to a second certificate that authority
//! signed, after the check: its clients take it, the gate must refuse it.

use crate::fixture::{through_gate, Authority, Box};
use std::sync::Arc;

use losos_pin_gate::{Gate, SystemNames, Trust};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[tokio::test]
async fn a_certificate_swapped_in_after_the_check_is_refused_though_trusted() {
    let authority = Authority::new();
    let the_box = Box::start(authority.first(), "first").await;
    let trusting = Authority::client(std::slice::from_ref(authority.root()));

    // The check before navigation: the app pins the certificate it saw.
    let pin = Sha256::digest(authority.first().0.as_ref())
        .iter()
        .fold(String::new(), |text, byte| text + &format!("{byte:02x}"));
    let gate = Gate::start(None, Arc::new(SystemNames)).await.unwrap();
    let gate_leaf = gate.hold("127.0.0.1", Trust::Pinned(pin)).unwrap();
    assert!(through_gate(&gate, "127.0.0.1", the_box.port(), &gate_leaf)
        .await
        .ends_with("first"));

    // Someone else's certificate for the same address, from an authority
    // the computer trusts: a direct connection takes it.
    the_box.swap(authority.second(), "second");
    assert!(the_box.direct(&trusting).await.unwrap().ends_with("second"));

    // Through the gate it never reaches the page.
    let refused = through_gate(&gate, "127.0.0.1", the_box.port(), &gate_leaf).await;
    assert!(refused.starts_with("HTTP/1.1 502"), "{refused}");

    // And the pinned one is let through again once it is back.
    the_box.swap(authority.first(), "first");
    assert!(through_gate(&gate, "127.0.0.1", the_box.port(), &gate_leaf)
        .await
        .ends_with("first"));
}

#[tokio::test]
async fn a_held_box_is_not_reached_in_the_clear() {
    let gate = Gate::start(None, Arc::new(SystemNames)).await.unwrap();
    gate.hold("Box.Local.", Trust::Public).unwrap();
    let mut tcp = TcpStream::connect(gate.proxy_url().trim_start_matches("http://"))
        .await
        .unwrap();
    tcp.write_all(b"GET http://box.local/ HTTP/1.1\r\nHost: box.local\r\n\r\n")
        .await
        .unwrap();
    let mut answer = String::new();
    let _ = tcp.read_to_string(&mut answer).await;
    assert!(answer.starts_with("HTTP/1.1 502"), "{answer}");
}

#[tokio::test]
async fn the_key_hash_is_chromiums_spki_form() {
    let gate = Gate::start(None, Arc::new(SystemNames)).await.unwrap();
    // base64 of 32 bytes is 44 characters, ending in one '='.
    assert_eq!(gate.key_hash().len(), 44);
    assert!(gate.key_hash().ends_with('='));
}
