use super::*;

/// A legacy transaction taken apart: its keys with their signer and
/// writable flags, and each instruction as (program, accounts, data).
struct Decoded {
    keys: Vec<([u8; 32], bool, bool)>,
    ixs: Vec<([u8; 32], Vec<usize>, Vec<u8>)>,
}

fn decode(wire: &str, signer: &[u8; 32]) -> Decoded {
    let wire = base64_decode(wire).unwrap();
    assert_eq!(wire[0], 1, "one signature");
    let (signature, message) = (&wire[1..65], &wire[65..]);
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, signer)
        .verify(message, signature)
        .expect("signed by the releaser");
    let (signers, ro_signers, ro) = (
        usize::from(message[0]),
        usize::from(message[1]),
        usize::from(message[2]),
    );
    let n = usize::from(message[3]);
    let mut at = 4;
    let mut keys = Vec::new();
    for i in 0..n {
        let k = word(message, at);
        at += 32;
        let is_signer = i < signers;
        let writable = if is_signer {
            i < signers - ro_signers
        } else {
            i < n - ro
        };
        keys.push((k, is_signer, writable));
    }
    at += 32; // blockhash
    let count = usize::from(message[at]);
    at += 1;
    let mut ixs = Vec::new();
    for _ in 0..count {
        let program = keys[usize::from(message[at])].0;
        let len = usize::from(message[at + 1]);
        let accounts = message[at + 2..at + 2 + len]
            .iter()
            .map(|i| usize::from(*i))
            .collect();
        at += 2 + len;
        let dlen = usize::from(message[at]);
        let data = message[at + 1..at + 1 + dlen].to_vec();
        at += 1 + dlen;
        ixs.push((program, accounts, data));
    }
    assert_eq!(at, message.len());
    Decoded { keys, ixs }
}

fn tap_parties() -> TapParties {
    TapParties::new(
        key("LosEscrow1111111111111111111111111111111111").unwrap(),
        key("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v").unwrap(),
        [8; 32],
        tap_id_bytes("tap-1"),
        &ChainTap::build()
            .buyer([2; 32])
            .seller([3; 32])
            .rate(1_000_000)
            .fee_bps(400)
            .settled_at(1_800_000_000)
            .closed_at(None)
            .done(),
    )
}

#[test]
fn a_tap_settle_names_the_programs_accounts_in_order() {
    let releaser = SolanaReleaser::from_seed(&[5; 32]);
    let p = tap_parties();
    let (wire, _) = tap_transaction(&releaser, &p, TapStep::Settle(1_500_000), &[9; 32]);
    let d = decode(&wire, &releaser.address());
    let config = config_address(&p.program, &p.treasury, &p.mint);
    let balance = balance_address(&p.program, &config, &p.buyer);
    let token = key(TOKEN_PROGRAM).unwrap();
    let ata = |o: &[u8; 32]| associated_token_address(o, &p.mint);
    // The seller's and the treasury's USDC accounts, then the settle.
    assert_eq!(d.ixs.len(), 3);
    let ata_program = key(ATA_PROGRAM).unwrap();
    assert_eq!(d.ixs[0].0, ata_program);
    assert_eq!(d.keys[d.ixs[0].1[1]].0, ata(&p.seller));
    assert_eq!(d.ixs[1].0, ata_program);
    assert_eq!(d.keys[d.ixs[1].1[1]].0, ata(&p.treasury));
    let (program, accounts, data) = &d.ixs[2];
    assert_eq!(*program, p.program);
    let mut want = vec![SETTLE_TAP];
    want.extend_from_slice(&1_500_000u64.to_le_bytes());
    assert_eq!(*data, want);
    assert_eq!(data[0], 9);
    // (key, signer, writable), in the program's order.
    let named: Vec<_> = accounts.iter().map(|i| d.keys[*i]).collect();
    assert_eq!(
        named,
        vec![
            (releaser.address(), true, true),
            (config, false, false),
            (
                tap_address(&p.program, &config, &p.buyer, &p.tap_id),
                false,
                true
            ),
            (balance, false, false),
            (vault_address(&p.program, &balance), false, true),
            (ata(&p.seller), false, true),
            (ata(&p.treasury), false, true),
            (p.buyer, false, true),
            (p.mint, false, false),
            (token, false, false),
        ]
    );
}

#[test]
fn a_tap_close_names_the_tap_and_its_buyer() {
    let releaser = SolanaReleaser::from_seed(&[5; 32]);
    let p = tap_parties();
    let (wire, signature) = tap_transaction(&releaser, &p, TapStep::Close, &[9; 32]);
    let d = decode(&wire, &releaser.address());
    let config = config_address(&p.program, &p.treasury, &p.mint);
    assert_eq!(d.ixs.len(), 1);
    let (program, accounts, data) = &d.ixs[0];
    assert_eq!(*program, p.program);
    assert_eq!(*data, vec![CLOSE_TAP]);
    assert_eq!(data[0], 8);
    let named: Vec<_> = accounts.iter().map(|i| d.keys[*i]).collect();
    assert_eq!(
        named,
        vec![
            (releaser.address(), true, true),
            (config, false, false),
            (
                tap_address(&p.program, &config, &p.buyer, &p.tap_id),
                false,
                true
            ),
            (p.buyer, false, true),
        ]
    );
    assert_eq!(
        base58_decode(&signature).unwrap(),
        base64_decode(&wire).unwrap()[1..65].to_vec()
    );
}
