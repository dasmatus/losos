use super::*;

mod balances;
mod deposits;
mod tap_orders;

#[test]
fn only_a_program_nobody_can_upgrade_is_final() {
    // What solana-test-validator 4.0.3 answers for `--bpf-program` (the
    // zero authority) and `--upgradeable-program` (a real one), and what
    // `set-upgrade-authority --final` leaves (none).
    let mut program = vec![2, 0, 0, 0];
    program.extend([7u8; 32]);
    assert_eq!(programdata_of(&program), Some([7u8; 32]));
    assert_eq!(programdata_of(&program[..35]), None);
    assert_eq!(programdata_of(&[3, 0, 0, 0]), None);

    let head = |authority: Option<[u8; 32]>| {
        let mut d = vec![3, 0, 0, 0];
        d.extend(5u64.to_le_bytes());
        match authority {
            None => d.extend([0u8; 33]),
            Some(a) => {
                d.push(1);
                d.extend(a);
            }
        }
        d
    };
    assert!(upgrade_is_final(&head(None)));
    assert!(upgrade_is_final(&head(Some([0; 32]))));
    assert!(!upgrade_is_final(&head(Some([9; 32]))));
    assert!(!upgrade_is_final(&head(Some([9; 32]))[..13]));
    let mut wrong = head(None);
    wrong[0] = 2;
    assert!(!upgrade_is_final(&wrong));
    assert!(!upgrade_is_final(&[]));
}

#[test]
fn program_addresses_match_the_runtime() {
    // `solana find-program-derived-address` gives the same two.
    let owner = key("9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM").unwrap();
    let usdc = key("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v").unwrap();
    assert_eq!(
        base58_encode(&associated_token_address(&owner, &usdc)),
        "FGETo8T8wMcN2wCjav8VK6eh3dLk63evNDPxzLSJra8B"
    );
    let program = key("LosEscrow1111111111111111111111111111111111").unwrap();
    assert_eq!(
        base58_encode(&vault_address(&program, &owner)),
        "92UMAvkSCU1ATw3VWw8b1kXV16DHQS7G3hxjeCSzyjHL"
    );
    assert!(Addresses::on_curve(&owner));
}

#[test]
fn base64_round_trips() {
    for n in 0..10u8 {
        let bytes: Vec<u8> = (0..n).map(|i| i.wrapping_mul(37)).collect();
        assert_eq!(base64_decode(&base64_encode(&bytes)).unwrap(), bytes);
    }
    assert_eq!(base64_encode(b"Man"), "TWFu");
    assert_eq!(base64_encode(b"Ma"), "TWE=");
}

#[test]
fn the_releaser_is_a_key_of_its_own_and_never_prints() {
    let r = SolanaReleaser::from_seed(&[5; 32]);
    assert_eq!(
        format!("{r:?}"),
        format!("SolanaReleaser {{ address: {:?} }}", r.address_base58())
    );
    assert!(Addresses::on_curve(&r.address()));
}
