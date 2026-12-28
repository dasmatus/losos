use super::*;
use crate::monero::address::MoneroAddress;

// A regtest wallet made for these tests; its funds never existed
// anywhere else. The keys are public test data.
/// Addresses the Monero project publishes.
enum Published {
    Address,
    Subaddress,
}

impl Published {
    fn text(&self) -> &'static str {
        match self {
            Self::Address => "43zQiVx36vm3hJRF36yL5REQD8xbw1k4SXAPvHRnFwkYYpneprfrQTwekqufJnmjB8bpRWayeRPAE1jiLX3BNBkLFoGA5wD",
            Self::Subaddress => "85y2xadA6utEvsULSVVKBNRXuEeGnTwvZXspACFSmHm7UvW9XvqHKW2GWX7pEadnt1R7LeGCeiZqxTSHzzCSEYXC9yXbWL8",
        }
    }
}

#[test]
fn a_primary_address_decodes_with_its_network() {
    let address = Published::Address.text();
    let a = MoneroAddress::parse_address(address).expect("decodes");
    assert_eq!(a.net, Net::Main);
    assert!(a.net.fits("mainnet"));
    assert!(a.net.fits("fakechain"));
    assert!(!a.net.fits("stagenet"));
}

#[test]
fn subaddresses_typos_and_noise_are_refused() {
    let address = Published::Address.text();
    let subaddress = Published::Subaddress.text();
    assert_eq!(
        MoneroAddress::parse_address(subaddress),
        Err("send the wallet's primary address, the one starting with 4, not a subaddress")
    );
    let mut typo = address.to_string();
    typo.replace_range(40..41, if &address[40..41] == "a" { "b" } else { "a" });
    assert!(MoneroAddress::parse_address(&typo).is_err());
    assert!(MoneroAddress::parse_address("").is_err());
    assert!(MoneroAddress::parse_address(&address[..94]).is_err());
    assert!(MoneroAddress::parse_address("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu").is_err());
}

#[test]
fn base58_blocks_keep_leading_zeros() {
    // "11" is a two-character block of one zero byte.
    assert_eq!(MoneroAddress::base58_decode("11"), Some(vec![0]));
    assert_eq!(
        MoneroAddress::base58_decode("1111111111111"),
        Some(vec![0; 9])
    );
    // A tail block too big for its length is refused.
    assert_eq!(MoneroAddress::base58_decode("zz"), None);
    assert_eq!(MoneroAddress::base58_decode("0"), None);
}

#[test]
fn view_keys_are_checked_against_the_address() {
    use curve25519_dalek::{EdwardsPoint, Scalar};
    // Build an address from two known scalars, so the test carries no
    // key anyone uses.
    let view = Scalar::from_bytes_mod_order([7u8; 32]);
    let spend = Scalar::from_bytes_mod_order([9u8; 32]);
    let a = Address {
        net: Net::Main,
        spend: EdwardsPoint::mul_base(&spend).compress().to_bytes(),
        view: EdwardsPoint::mul_base(&view).compress().to_bytes(),
    };
    let hex = |s: &Scalar| crate::identity::to_hex(&s.to_bytes());
    assert_eq!(check_view_key(&a, &hex(&view)), Ok(()));
    assert_eq!(
        check_view_key(&a, &hex(&spend)),
        Err("that is the spend key; never send it to anyone. Send the view key")
    );
    let other = Scalar::from_bytes_mod_order([3u8; 32]);
    assert_eq!(
        check_view_key(&a, &hex(&other)),
        Err("that view key does not belong to this address")
    );
    assert!(check_view_key(&a, "ff".repeat(32).as_str()).is_err());
    assert!(check_view_key(&a, "xyz").is_err());
}

#[test]
fn test_edges_watch_test_networks_and_live_edges_mainnet() {
    for n in ["testnet", "stagenet", "fakechain"] {
        assert!(nettype_fits(n, true));
        assert!(!nettype_fits(n, false));
    }
    assert!(nettype_fits("mainnet", false));
    assert!(!nettype_fits("mainnet", true));
}

#[test]
fn digest_matches_rfc_2617s_example() {
    // RFC 2617 section 3.5, with POST in place of GET.
    let header = digest_header(
        "Mufasa",
        "Circle Of Life",
        "testrealm@host.com",
        "dcd98b7102dd2f0e8b11d0f600bfb0c093",
        "/dir/index.html",
        "0a4f113b",
    );
    let ha1 = md5_hex("Mufasa:testrealm@host.com:Circle Of Life");
    assert_eq!(ha1, "939e7578ed9e3c518a452acee763bce9");
    let ha2 = md5_hex("POST:/dir/index.html");
    let want = md5_hex(&format!(
        "{ha1}:dcd98b7102dd2f0e8b11d0f600bfb0c093:00000001:0a4f113b:auth:{ha2}"
    ));
    assert!(header.contains(&format!("response=\"{want}\"")));
}

#[test]
fn the_md5_challenge_is_picked() {
    let mut h = reqwest::header::HeaderMap::new();
    h.append(
        reqwest::header::WWW_AUTHENTICATE,
        "Digest qop=\"auth\",algorithm=MD5-sess,realm=\"monero-rpc\",nonce=\"a\",stale=false"
            .parse()
            .unwrap(),
    );
    h.append(
        reqwest::header::WWW_AUTHENTICATE,
        "Digest qop=\"auth\",algorithm=MD5,realm=\"monero-rpc\",nonce=\"b\",stale=false"
            .parse()
            .unwrap(),
    );
    assert_eq!(
        challenge(&h),
        Some(("monero-rpc".to_string(), "b".to_string()))
    );
}

#[test]
fn transfers_count_once_and_skip_locked_or_old_ones() {
    let t = |tx: &str, minor: u64, height: u64, unlock: u64| {
        json!({"txid": tx, "amount": 1_500_000_000_000u64, "confirmations": 3,
               "height": height, "timestamp": 1_791_999_090u64, "unlock_time": unlock,
               "double_spend_seen": false, "subaddr_index": {"major": 0, "minor": minor}})
    };
    let reply = json!({
        "in": [t("a", 1, 81, 0), t("old", 1, 10, 0), t("locked", 1, 81, 500), t("other", 2, 81, 0)],
        "pool": [t("a", 1, 0, 0), t("b", 1, 0, 0)],
    });
    let got = transfers_to(&reply, 1, 50);
    assert_eq!(got.len(), 2);
    assert_eq!(*got[0].tx(), "a");
    assert_eq!(got[0].confirmations(), 3);
    assert_eq!(got[0].amount(), 1_500_000_000_000);
    assert_eq!(*got[1].tx(), "b");
    assert_eq!(got[1].confirmations(), 0);
}

#[test]
fn wallet_names_are_stable_and_safe() {
    let address = Published::Address.text();
    let n = wallet_name(address);
    assert_eq!(n, wallet_name(address));
    assert_eq!(n.len(), "losos-".len() + 24);
    assert!(n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
}
