use super::*;

/// The program's own bytes for these accounts, from its test
/// `the_layouts_the_edge_reads_are_pinned`, written with
/// `losos_escrow::state`. Change both together.
enum Fixture {
    Balance,
    ClosedTap,
    OpenTap,
}

impl Fixture {
    fn text(&self) -> &'static str {
        match self {
            Self::Balance => "03fefd0001010101010101010101010101010101010101010101010101010101010101010202020202020202020202020202020202020202020202020202020202020202c0cf6a000000000000754c6b00000000",
            Self::ClosedTap => "04ff0100010101010101010101010101010101010101010101010101010101010101010102020202020202020202020202020202020202020202020202020202020202020303030303030303030303030303030303030303030303030303030303030303040404040404040404040404040404040404040404040404040404040404040440420f000000000000d2496b0000000010e0496b000000009001",
            Self::OpenTap => "04ff0000010101010101010101010101010101010101010101010101010101010101010102020202020202020202020202020202020202020202020202020202020202020303030303030303030303030303030303030303030303030303030303030303040404040404040404040404040404040404040404040404040404040404040440420f000000000000d2496b0000000000000000000000009001",
        }
    }
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn balances_and_taps_decode_as_the_program_writes_them() {
    let balance_wire = Fixture::Balance.text();
    let closed_wire = Fixture::ClosedTap.text();
    let open_wire = Fixture::OpenTap.text();
    let b = BalanceData::read(&hex(balance_wire)).unwrap();
    assert_eq!(
        b,
        BalanceData {
            config: [1; 32],
            buyer: [2; 32],
            asked: 7_000_000,
            not_before: 1_800_172_800,
        }
    );
    let closed = TapData::read(&hex(closed_wire)).unwrap();
    assert_eq!(
        closed,
        TapData {
            config: [1; 32],
            buyer: [2; 32],
            seller: [3; 32],
            id: [4; 32],
            rate: 1_000_000,
            settled_at: 1_800_000_000,
            closed_at: Some(1_800_003_600),
            fee_bps: 400,
        }
    );
    assert_eq!(
        closed.chain(),
        ChainTap::build()
            .buyer([2; 32])
            .seller([3; 32])
            .rate(1_000_000)
            .fee_bps(400)
            .settled_at(1_800_000_000)
            .closed_at(Some(1_800_003_600))
            .done()
    );
    let open = TapData::read(&hex(open_wire)).unwrap();
    assert_eq!(open.closed_at, None);
    assert_eq!(open.chain().closed_at(), None);
    // Not a balance or a tap: the wrong length, tag or closed flag.
    assert_eq!(BalanceData::read(&hex(open_wire)), None);
    assert_eq!(TapData::read(&hex(balance_wire)), None);
    let mut data = hex(open_wire);
    data[2] = 2;
    assert_eq!(TapData::read(&data), None);
    assert_eq!(TapData::read(&data[..157]), None);
    let mut token = vec![0u8; 165];
    token[64..72].copy_from_slice(&42u64.to_le_bytes());
    assert_eq!(token_amount(&token), Some(42));
    assert_eq!(token_amount(&token[..164]), None);
}

#[test]
fn tap_addresses_match_the_runtime() {
    // `solana find-program-derived-address LosEscrow1… string:tap
    // pubkey:<config> pubkey:<buyer> hex:04…04` and `string:balance
    // pubkey:<config> pubkey:<buyer>`.
    let program = key("LosEscrow1111111111111111111111111111111111").unwrap();
    let config = key("9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM").unwrap();
    let buyer = key("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v").unwrap();
    assert_eq!(
        base58_encode(&tap_address(&program, &config, &buyer, &[4; 32])),
        "5Gbz1iYxjC5fegQqLZ7y5XxoR49y17gDhNQGjqzXWkWY"
    );
    assert_eq!(
        base58_encode(&balance_address(&program, &config, &buyer)),
        "4p1yaXiRqaKiAUnnaeZStCXtG4krcWCnTnddBvDdXTHx"
    );
    // SHA-256 of the edge's tap id.
    let mut want = [0u8; 32];
    want.copy_from_slice(&hex(
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    ));
    assert_eq!(tap_id_bytes("abc"), want);
    assert_ne!(tap_id_bytes("tap-1"), tap_id_bytes("tap-2"));
}
