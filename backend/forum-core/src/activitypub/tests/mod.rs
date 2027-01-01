use super::{Actor, Call, Keys, Remote, Signatures, WebFinger};
use crate::records::Article;
use alloc::{string::String, vec::Vec};
use core::convert::Infallible;
use rsa::{
    rand_core::{TryCryptoRng, TryRng},
    sha2::{Digest, Sha256},
};
use serde_json::json;

mod inbox;
mod reading;

/// Bytes from a counter's hashes: the same on every run, for tests only.
struct Counted(u64);

impl TryRng for Counted {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        let mut bytes = [0; 4];
        self.try_fill_bytes(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        let mut bytes = [0; 8];
        self.try_fill_bytes(&mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
        for chunk in dst.chunks_mut(32) {
            self.0 += 1;
            chunk.copy_from_slice(&Sha256::digest(self.0.to_le_bytes())[..chunk.len()]);
        }
        Ok(())
    }
}

impl TryCryptoRng for Counted {}

fn article() -> Article {
    Article::build()
        .id(1)
        .author("eva".into())
        .slug("hello".into())
        .title("Hello".into())
        .summary("s".into())
        .body("b".into())
        .html("<p>b</p>".into())
        .published(1_700_000_000)
        .updated(None)
        .done()
}

#[test]
fn actor_and_article_addresses() {
    let a = Actor::new("https://box.example", "eva");
    let doc = a.document("Eva", "PEM");
    assert_eq!(doc["inbox"], "https://box.example/blog/eva/inbox");
    assert_eq!(
        doc["publicKey"]["id"],
        "https://box.example/blog/eva#main-key"
    );
    let create = a.activity("Create", &article());
    assert_eq!(create["object"]["id"], "https://box.example/blog/eva/hello");
    assert_eq!(create["object"]["published"], "2023-11-14T22:13:20Z");
    assert_eq!(a.outbox_document(&[article()])["totalItems"], 1);
    assert_eq!(a.saved(&article(), true), create);
    assert_eq!(a.saved(&article(), false)["type"], "Update");
}

#[test]
fn webfinger_only_answers_for_this_host() {
    assert_eq!(
        WebFinger::name("acct:eva@box.example", "box.example"),
        Some("eva")
    );
    assert_eq!(
        WebFinger::name("acct:eva@other.example", "box.example"),
        None
    );
    assert_eq!(WebFinger::name("eva@box.example", "box.example"), None);
    assert_eq!(WebFinger::handle("eva", "box.example"), "@eva@box.example");
    let w = WebFinger::document("https://box.example", "box.example", "eva");
    assert_eq!(w["links"][0]["href"], "https://box.example/blog/eva");
}

#[test]
fn a_signed_post_verifies_and_a_changed_one_does_not() {
    let mut random = Counted(7);
    let (public, private) = Keys::make(&mut random).unwrap();
    let body = br#"{"type":"Follow"}"#;
    let now = 1_700_000_000;
    let signed = Signatures::sign_post(
        &private,
        "https://a.example/u#k",
        "https://box.example/blog/eva/inbox",
        body,
        now,
        &mut random,
    )
    .unwrap();
    let headers: Vec<(&str, String)> = signed
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    let sig_header = &signed.iter().find(|(k, _)| k == "signature").unwrap().1;
    let sig = Signatures::parse_signature(sig_header).unwrap();
    assert_eq!(*sig.key_id(), "https://a.example/u#k");
    Signatures::verify(&sig, &public, "/blog/eva/inbox", &headers, body, now + 10).unwrap();
    assert!(Signatures::verify(&sig, &public, "/blog/eva/inbox", &headers, b"{}", now).is_err());
    assert!(Signatures::verify(&sig, &public, "/blog/jan/inbox", &headers, body, now).is_err());
    assert!(
        Signatures::verify(&sig, &public, "/blog/eva/inbox", &headers, body, now + 7200).is_err()
    );
}

/// Whether a stranger's server at `ip` is called.
fn reachable(ip: &str) -> bool {
    let call = Call::to("https://example.com/", false).unwrap();
    call.pick([ip.parse().unwrap()].into_iter()).is_ok()
}

#[test]
fn strangers_cannot_point_the_box_at_its_lan() {
    for ip in [
        "127.0.0.1",
        "10.0.0.1",
        "192.168.1.1",
        "172.16.0.1",
        "169.254.1.1",
        "100.64.0.1",
        "::1",
        "fd00::1",
        "fe80::1",
        "::ffff:10.0.0.1",
        "0.0.0.0",
        // A private address inside NAT64 and 6to4.
        "64:ff9b::a00:1",
        "2002:a00:1::1",
    ] {
        assert!(!reachable(ip), "{ip}");
    }
    for ip in ["1.1.1.1", "2a00:1450::1"] {
        assert!(reachable(ip), "{ip}");
    }
    assert!(Call::to("http://example.com/", false).is_err());
    let lan = Call::to("https://127.0.0.1/", false).unwrap();
    assert!(lan
        .pick(["127.0.0.1".parse().unwrap()].into_iter())
        .is_err());
}
