//! A wallet bound to a box: published as an ENS-style TXT record at the
//! box's names, looked for in public DNS, and checked at its domains.

use std::time::Duration;

use k256::ecdsa::SigningKey;
use losos_registrar::domains::{self, box_label, challenge_token, ens_record, wallet_message};
use losos_registrar::identity::to_hex as hex;
use serde_json::{json, Value};
use sha3::{Digest, Keccak256};

use super::common::{self, Edge, DNS_ZONE, EDGE_IPV4, GOOD_TOKEN};
use super::{auth, list, market_state, scratch, tenants, with, zone, Doh, MATT_UUID, THIRD_TOKEN};

/// A wallet's key and lowercase address.
fn wallet(seed: u8) -> (SigningKey, String) {
    let mut secret = [0u8; 32];
    secret[31] = seed;
    let key = SigningKey::from_bytes((&secret).into()).expect("key");
    let point = key.verifying_key().to_sec1_point(false);
    let digest: [u8; 32] = Keccak256::digest(&point.as_bytes()[1..]).into();
    (key, format!("0x{}", hex(&digest[12..])))
}

/// What `personal_sign` in a wallet returns for `message`.
fn personal_sign(key: &SigningKey, message: &str) -> String {
    let mut data = format!("\x19Ethereum Signed Message:\n{}", message.len()).into_bytes();
    data.extend_from_slice(message.as_bytes());
    let digest: [u8; 32] = Keccak256::digest(&data).into();
    let (signature, recid) = key.sign_prehash_recoverable(&digest);
    format!(
        "0x{}{:02x}",
        hex(&signature.to_bytes()),
        u8::from(recid) + 27
    )
}

/// A bind request for `address` with `signature`.
fn bind(address: &str, signature: &str) -> Value {
    let mut body = auth("mattbox", GOOD_TOKEN);
    body["address"] = json!(address);
    body["signature"] = json!(signature);
    body
}

/// Another wallet's signature, a signature for another box, an address
/// alone and another box's token are refused. The address and signature.
async fn refused_binds(edge: &Edge) -> (String, String) {
    let (wkey, address) = wallet(7);
    let message = wallet_message(DNS_ZONE, "mattbox", &address);
    let signature = personal_sign(&wkey, &message);
    let (other_key, _) = wallet(8);
    let for_thirdbox = personal_sign(&wkey, &wallet_message(DNS_ZONE, "thirdbox", &address));
    for body in [
        bind(&address, &personal_sign(&other_key, &message)),
        bind(&address, &for_thirdbox),
        with(auth("mattbox", GOOD_TOKEN), "address", &address),
    ] {
        let (status, body) = edge.post("/domains/wallet", body).await;
        assert_eq!(status, 400, "{body}");
    }
    let mut stolen = bind(&address, &signature);
    stolen["token"] = json!(THIRD_TOKEN);
    let (status, _) = edge.post("/domains/wallet", stolen).await;
    assert_eq!(status, 401);
    assert!(!zone(edge).contains(" TXT "));
    (address, signature)
}

/// Bound: the view says so, both names carry the record, and it is kept
/// on disk with the signature that allowed it. The record.
async fn bound(edge: &Edge, address: &str, signature: &str, label: &str) -> String {
    let mixed = address.to_uppercase().replacen("0X", "0x", 1);
    let (status, body) = edge.post("/domains/wallet", bind(&mixed, signature)).await;
    assert_eq!(status, 200, "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["wallet"]["address"], address);
    let record = ens_record(address);
    assert_eq!(v["wallet"]["record"], record.as_str());
    for owner in ["mattbox", label] {
        let line = format!("{owner} IN TXT \"{record}\"");
        let shown = edge.wait_for(|| zone(edge).contains(&line)).await;
        assert!(shown, "{line}\n{}", zone(edge));
    }
    let stored = std::fs::read_to_string(edge.dir().join("domains.json")).unwrap();
    let kept = stored.contains(address) && stored.contains(&signature[2..20]);
    assert!(kept, "{stored}");
    // Only this box's names.
    assert_eq!(zone(edge).matches(" IN TXT ").count(), 2, "{}", zone(edge));
    record
}

/// Wait until `name`'s published state reads `want`. A name not found yet
/// is looked up again every half minute.
async fn wait_published(edge: &Edge, name: &str, want: &str) -> Value {
    let mut v = Value::Null;
    for _ in 0..(10 * (domains::PENDING_RECHECK_SECS + 10)) {
        v = list(edge, "mattbox", GOOD_TOKEN).await;
        if v["wallet"]["published"][name] == want {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("{name} never read {want}: {v}");
}

/// Whether a buyer's wallet finds the record is public DNS's say: nothing
/// while the zone is not delegated, then unsigned, then validated. Once
/// found, it is rechecked hourly, not every pass.
async fn published(edge: &Edge, doh: &Doh, target: &str, record: &str) {
    let hostname = "mattbox.boxes.example.test";
    let v = wait_published(edge, hostname, "missing").await;
    assert_eq!(v["wallet"]["published"][target], "missing", "{v}");
    assert!(v["wallet"]["published_at"].is_u64(), "{v}");
    let txt = format!("\"{record}\"");
    doh.set_validated(hostname, "TXT", &[(16, &txt)], false);
    wait_published(edge, hostname, "unsigned").await;
    doh.set(hostname, "TXT", &[(16, &txt)]);
    doh.set(target, "TXT", &[(16, &txt)]);
    wait_published(edge, hostname, "found").await;
    let v = wait_published(edge, target, "found").await;
    let checked = v["wallet"]["published_at"].as_u64().unwrap();
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let v = list(edge, "mattbox", GOOD_TOKEN).await;
    assert_eq!(v["wallet"]["published_at"].as_u64(), Some(checked), "{v}");
}

/// An owner's domain: the record at the domain is looked up and reported.
async fn at_a_domain(edge: &Edge, doh: &Doh, record: &str) {
    let domain = "cloud.example.org";
    let token = challenge_token(domain, MATT_UUID, "mattbox");
    let challenge = format!("_losos-challenge.{domain}");
    doh.set(&challenge, "TXT", &[(16, &format!("\"{token}\""))]);
    doh.set(domain, "A", &[(1, EDGE_IPV4)]);
    doh.set(domain, "TXT", &[(16, &format!("\"{record}\""))]);
    let added = with(auth("mattbox", GOOD_TOKEN), "domain", domain);
    let (status, body) = edge.post("/domains/add", added).await;
    assert_eq!(status, 201, "{body}");
    let mut found = Value::Null;
    for _ in 0..100 {
        found = list(edge, "mattbox", GOOD_TOKEN).await["domains"][0].clone();
        if found["wallet"] == "found" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(found["wallet"], "found", "{found}");
    assert_eq!(found["status"], "live", "{found}");
}

/// Unbound: the records go, and the domains stop reporting.
async fn unbound(edge: &Edge, address: &str) {
    let (status, body) = edge
        .post("/domains/wallet", auth("mattbox", GOOD_TOKEN))
        .await;
    assert_eq!(status, 200, "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["wallet"], Value::Null);
    assert_eq!(v["domains"][0]["wallet"], Value::Null);
    let gone = edge.wait_for(|| !zone(edge).contains(" TXT ")).await;
    assert!(gone, "{}", zone(edge));
    let stored = std::fs::read_to_string(edge.dir().join("domains.json")).unwrap();
    assert!(!stored.contains(address), "{stored}");
    assert!(!stored.contains("published"), "{stored}");
}

#[tokio::test]
async fn a_bound_wallet_is_published_at_the_box_names_and_checked_at_its_domains() {
    let doh = Doh::start().await;
    let scratch = scratch("wallet");
    let gateway = common::claimed_gateway(&scratch);
    let (tenants, state) = (tenants(), market_state());
    let edge =
        Edge::start_with_domains("dom-wallet", &tenants, &state, Some(gateway), &doh.url).await;
    let (status, _) = edge
        .register("mattbox", "mattbox.boxes.example.test", GOOD_TOKEN)
        .await;
    assert_eq!(status, 200);
    let label = box_label(MATT_UUID);
    let target = format!("{label}.{DNS_ZONE}");
    // Before: the box's names, no wallet, and no TXT in the zone.
    let v = list(&edge, "mattbox", GOOD_TOKEN).await;
    assert_eq!(v["box"], "mattbox");
    assert_eq!(v["zone"], DNS_ZONE);
    let expected = json!(["mattbox.boxes.example.test", target.as_str()]);
    assert_eq!(v["names"], expected);
    assert_eq!(v["wallet"], Value::Null);
    let in_zone = format!("{label} IN A");
    assert!(edge.wait_for(|| zone(&edge).contains(&in_zone)).await);
    assert!(!zone(&edge).contains(" TXT "), "{}", zone(&edge));
    let (address, signature) = refused_binds(&edge).await;
    let record = bound(&edge, &address, &signature, &label).await;
    published(&edge, &doh, &target, &record).await;
    at_a_domain(&edge, &doh, &record).await;
    unbound(&edge, &address).await;
    edge.shutdown().await;
    let _ = std::fs::remove_dir_all(scratch);
}
