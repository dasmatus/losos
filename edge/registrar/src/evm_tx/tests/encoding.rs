use super::*;

#[test]
fn the_key_names_its_address_and_never_prints_itself() {
    let r = Releaser::from_hex(key()).unwrap();
    assert_eq!(
        r.address_hex(),
        "0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266"
    );
    assert!(!format!("{r:?}").contains(key()));
    assert!(Releaser::from_hex("0x").is_none());
    assert!(Releaser::from_hex(&key()[2..]).is_none());
    assert!(Releaser::from_hex(&format!("0x{}\n", key())).is_some());
}

#[test]
fn a_made_key_is_the_shape_the_seal_script_takes() {
    let (a, hex) = Releaser::generate().unwrap();
    let (b, _) = Releaser::generate().unwrap();
    // modules/edge-credentials.nix: `(0x)?[0-9a-fA-F]{64}`.
    assert_eq!(hex.len(), 64);
    assert!(hex.bytes().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(Releaser::from_hex(&hex).unwrap().address(), a.address());
    assert_ne!(a.address(), b.address());
}

/// Each against `cast calldata`, with a signature of 65 `ab` bytes
/// ending in `1b`.
#[test]
fn call_data_is_what_cast_encodes() {
    let mut sig = vec![0xab; 64];
    sig.push(0x1b);
    let hex = |d: Vec<u8>| crate::identity::to_hex(&d);
    let tail = "0000000000000000000000000000000000000000000000000000000000000041\
        abababababababababababababababababababababababababababababababab\
        abababababababababababababababababababababababababababababababab\
        1b00000000000000000000000000000000000000000000000000000000000000";
    assert_eq!(
        hex(release_data(7, std::slice::from_ref(&sig))),
        [
            "1aa4c26a",
            "0000000000000000000000000000000000000000000000000000000000000007",
            "0000000000000000000000000000000000000000000000000000000000000040",
            "0000000000000000000000000000000000000000000000000000000000000001",
            "0000000000000000000000000000000000000000000000000000000000000020",
            tail,
        ]
        .concat()
    );
    assert_eq!(
        hex(refund_data(1, &[])),
        [
            "1df60d97",
            "0000000000000000000000000000000000000000000000000000000000000001",
            "0000000000000000000000000000000000000000000000000000000000000040",
            "0000000000000000000000000000000000000000000000000000000000000000",
        ]
        .concat()
    );
    assert_eq!(
        hex(settle_data(7, 2_500_000, &[sig.clone(), sig])),
        [
            "0e0f4b0c",
            "0000000000000000000000000000000000000000000000000000000000000007",
            "00000000000000000000000000000000000000000000000000000000002625a0",
            "0000000000000000000000000000000000000000000000000000000000000060",
            "0000000000000000000000000000000000000000000000000000000000000002",
            "0000000000000000000000000000000000000000000000000000000000000040",
            "00000000000000000000000000000000000000000000000000000000000000c0",
            tail,
            tail,
        ]
        .concat()
    );
}

#[test]
fn rlp_encodes_the_edge_cases() {
    assert_eq!(rlp_uint(0), vec![0x80]);
    assert_eq!(rlp_uint(0x7f), vec![0x7f]);
    assert_eq!(rlp_uint(0x80), vec![0x81, 0x80]);
    assert_eq!(rlp_uint(1024), vec![0x82, 0x04, 0x00]);
    assert_eq!(rlp_list(&[]), vec![0xc0]);
    let long = vec![0xaa; 60];
    assert_eq!(&rlp_bytes(&long)[..2], &[0xb8, 60]);
}

/// The same call signed by `cast mktx` (Foundry 1.5.1):
/// `cast mktx --private-key $key() --chain 84532 --nonce 3 --gas-limit 90000
///  --priority-gas-price 1000000 --gas-price 2000000000
///  0x1111111111111111111111111111111111111111 'release(uint256)' 7`.
/// Both sign deterministically (RFC 6979), so the bytes must match.
#[test]
fn a_release_signs_byte_for_byte_like_foundry() {
    let r = Releaser::from_hex(key()).unwrap();
    let call = Call {
        chain_id: 84532,
        nonce: 3,
        max_priority_fee: 1_000_000,
        max_fee: 2_000_000_000,
        gas: 90_000,
        to: [0x11; 20],
        // What foundry signed: the escrow's earlier one-argument call.
        data: call_data("release(uint256)", 7),
    };
    let (raw, hash) = sign(&r, &call);
    assert_eq!(raw, foundry_raw());
    assert_eq!(hash, stablecoin_hash(foundry_raw()));
}

fn stablecoin_hash(raw: &str) -> String {
    let bytes = stablecoin::decode_hex(raw).unwrap();
    format!(
        "0x{}",
        crate::identity::to_hex(&stablecoin::keccak256(&bytes))
    )
}

fn foundry_raw() -> &'static str {
    "0x02f89183014a3403830f4240847735940083015f9094111111111111111111111111111111111111111180a437bdc99b0000000000000000000000000000000000000000000000000000000000000007c080a07d9e1ba59223873c910ec009739efdc98ff52ebda49575f5b489cc05757479f6a07383db6f1cc7ac43b6a9844756599242865ae7297142ea5f61462a39a5e967e2"
}
