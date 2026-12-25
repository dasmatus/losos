use super::*;

// BIP 84's test vector account: m/84'/0'/0' of "abandon abandon ...
// about", as a zpub and as the xpub bitcoind reads.
/// One wallet's public key, in both of its spellings.
enum Wallet {
    Zpub,
    Xpub,
}

impl Wallet {
    fn text(&self) -> &'static str {
        match self {
            Self::Zpub => "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs",
            Self::Xpub => "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V",
        }
    }
}

#[test]
fn a_zpub_reads_as_the_xpub_of_native_segwit() {
    let zpub = Wallet::Zpub.text();
    let xpub = Wallet::Xpub.text();
    assert_eq!(
        Descriptor::descriptor_for(zpub),
        Some(format!("wpkh({xpub}/0/*)"))
    );
    assert_eq!(
        Descriptor::descriptor_for(xpub),
        Some(format!("wpkh({xpub}/0/*)"))
    );
}

#[test]
fn a_descriptor_passes_without_its_checksum() {
    let xpub = Wallet::Xpub.text();
    let d = format!("wpkh([73c5da0a/84h/0h/0h]{xpub}/0/*)");
    assert_eq!(
        Descriptor::descriptor_for(&format!("{d}#abcdefgh")),
        Some(d.clone())
    );
    // Not ranged: one address, not one per order.
    assert_eq!(
        Descriptor::descriptor_for(&format!("wpkh({xpub}/0/0)")),
        None
    );
}

#[test]
fn a_public_key_holding_the_letters_prv_passes() {
    // Random base58 contains "prv" now and then; only a key's prefix says
    // whether it is private. The node's `hasprivatekeys` has the last word.
    let d = "wpkh([73c5da0a/84h/1h/0h]tpubDCprvXq/0/*)";
    assert_eq!(Descriptor::descriptor_for(d), Some(d.to_string()));
}

#[test]
fn private_keys_and_noise_are_refused() {
    let zpub = Wallet::Zpub.text();
    assert_eq!(Descriptor::descriptor_for("xprvNotARealKeyOnlyTheShapeOfOneNotARealKeyOnlyTheShapeOfOneNotARealKeyOnlyTheShapeOfOneNotARealKeyOnlyTheShapeOfOne"), None);
    assert_eq!(
        Descriptor::descriptor_for("wpkh(tprv8ZgxMBicQKsPd/0/*)"),
        None
    );
    assert_eq!(
        Descriptor::descriptor_for("wpkh([73c5da0a/84h/1h/0h]tprv8ZgxMBicQKsPd/0/*)"),
        None
    );
    assert_eq!(
        Descriptor::descriptor_for("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"),
        None
    );
    assert_eq!(Descriptor::descriptor_for(""), None);
    assert_eq!(Descriptor::descriptor_for("wpkh(a b/0/*)"), None);
    // A flipped character breaks the checksum.
    let mut broken = zpub.to_string();
    broken.replace_range(20..21, "X");
    assert_eq!(Descriptor::descriptor_for(&broken), None);
}

#[test]
fn test_edges_watch_test_chains_and_live_edges_main() {
    for chain in ["test", "testnet4", "signet", "regtest"] {
        assert!(chain_fits(chain, true));
        assert!(!chain_fits(chain, false));
    }
    assert!(chain_fits("main", false));
    assert!(!chain_fits("main", true));
}

#[test]
fn amounts_turn_into_satoshis() {
    assert_eq!(sats(&json!(0.000_123_45)), Some(12_345));
    assert_eq!(sats(&json!(1e-8)), Some(1));
    assert_eq!(sats(&json!(20_999_999.976_9)), Some(2_099_999_997_690_000));
    assert_eq!(sats(&json!(-0.1)), None);
}
