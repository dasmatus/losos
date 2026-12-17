use super::*;

/// A key made for these tests from a made-up spending key; nobody's
/// wallet holds it.
fn key(seed: u8, network: NetworkType) -> (FullViewingKey, ViewingKey) {
    let sk = Option::<orchard::keys::SpendingKey>::from(orchard::keys::SpendingKey::from_bytes(
        [seed; 32],
    ))
    .expect("a spending key");
    let fvk = FullViewingKey::from(&sk);
    let vk = ViewingKey {
        network,
        ivk: fvk.to_ivk(Scope::External),
    };
    (fvk, vk)
}

fn ufvk(fvk: &FullViewingKey, network: NetworkType) -> String {
    unified::Ufvk::try_from_items(
        unified::Revision::R0,
        vec![unified::Uitem::Data(unified::Fvk::Orchard(fvk.to_bytes()))],
    )
    .unwrap()
    .encode(&network)
}

#[test]
fn a_full_viewing_key_is_kept_as_its_incoming_part() {
    let (fvk, vk) = key(7, NetworkType::Main);
    let text = ufvk(&fvk, NetworkType::Main);
    assert!(text.starts_with("uview1"), "{text}");
    let parsed = parse_key(&text).expect("parses");
    assert_eq!(parsed.network, NetworkType::Main);
    let kept = parsed.encode();
    assert!(kept.starts_with("uivk1"), "{kept}");
    // The kept key reads back as the same key, and gives the same
    // addresses as the one the full key makes.
    let again = parse_key(&kept).expect("the kept key parses");
    assert_eq!(again.order_address(5), vk.order_address(5));
    assert_eq!(again.wallet_address(), vk.wallet_address());
}

#[test]
fn order_addresses_are_the_sellers_and_their_own() {
    let (_, vk) = key(7, NetworkType::Main);
    let a = vk.order_address(0);
    let b = vk.order_address(1);
    assert!(a.starts_with("u1"), "{a}");
    assert_ne!(a, b);
    assert_ne!(a, vk.wallet_address());
    assert_eq!(vk.order_address(1), b);
    // Only order addresses map back to an order number.
    let addr = vk.ivk.address_at(order_index(41));
    assert_eq!(vk.order_of(&addr), Some(41));
    assert_eq!(vk.order_of(&vk.ivk.address_at(41u32)), None);
    let (_, other) = key(8, NetworkType::Main);
    assert_eq!(other.order_of(&addr), None);
    let (_, test) = key(7, NetworkType::Test);
    assert!(test.order_address(0).starts_with("utest1"));
}

#[test]
fn spending_keys_seeds_and_addresses_are_refused_by_name() {
    // Made-up strings in the shape of secrets; none is a real key.
    for secret in [
        "secret-extended-key-main1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        "secret-orchard-sk-main1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq",
        "zxsk1notarealkeyonlytheshapeofone",
    ] {
        assert_eq!(parse_key(secret).err(), Some(SPENDING), "{secret}");
    }
    let seed = ["abandon"; 23].join(" ") + " art";
    assert_eq!(parse_key(&seed).err(), Some(SEED));
    // A WIF private key: base58check of 0x80 and 32 bytes of 0x01.
    let mut raw = vec![0x80u8];
    raw.extend([1u8; 32]);
    raw.push(1);
    let once = ring::digest::digest(&ring::digest::SHA256, &raw);
    let twice = ring::digest::digest(&ring::digest::SHA256, once.as_ref());
    raw.extend_from_slice(&twice.as_ref()[..4]);
    let wif = crate::solana::base58_encode(&raw);
    assert_eq!(parse_key(&wif).err(), Some(SPENDING));
    let (_, vk) = key(7, NetworkType::Main);
    assert!(parse_key(&vk.order_address(0))
        .err()
        .unwrap()
        .contains("that is an address"));
    assert!(parse_key("zxviews1qqqq").err().unwrap().contains("Sapling"));
    assert!(parse_key("").is_err());
    assert!(parse_key("uview1garbage").is_err());
}

#[test]
fn live_edges_settle_on_mainnet_and_test_edges_never_do() {
    assert!(network_fits(Network::Main, false));
    assert!(!network_fits(Network::Test, false));
    assert!(!network_fits(Network::Regtest, false));
    assert!(!network_fits(Network::Main, true));
    assert!(network_fits(Network::Test, true));
    assert!(network_fits(Network::Regtest, true));
    assert_eq!(Network::parse("mainnet"), Some(Network::Main));
    assert_eq!(Network::parse("main"), Some(Network::Main));
    assert_eq!(Network::parse("devnet"), None);
}

#[test]
fn operators_are_registrable_domains() {
    assert_eq!(operator("https://na.zec.rocks:443"), "zec.rocks");
    assert_eq!(operator("https://eu.zec.rocks:443/"), "zec.rocks");
    assert_eq!(
        operator("https://zec-node.cakewallet.com:443"),
        "cakewallet.com"
    );
    assert_eq!(operator("http://127.0.0.1:9067"), "127.0.0.1:9067");
    let urls = |u: &[&str]| u.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert!(!operators_enough(&urls(&[
        "https://na.zec.rocks:443",
        "https://eu.zec.rocks:443"
    ])));
    assert!(operators_enough(&urls(&DEFAULT_SERVERS)));
    assert_eq!(
        DEFAULT_SERVERS
            .iter()
            .map(|s| operator(s))
            .collect::<BTreeSet<_>>()
            .len(),
        DEFAULT_SERVERS.len()
    );
}

mod agreement;
