//! The USDC networks: one flag per network, all of one mode.

use super::{serve_args, serve_opts};
use losos_registrar::opts::parse;
use losos_registrar::stablecoin::ChainPublic;

fn base() -> &'static str {
    "network=base-sepolia,rpc=/run/c/usdc-rpc-base-sepolia,pay=0x1111111111111111111111111111111111111111,treasury=0x4444444444444444444444444444444444444444"
}
fn arb() -> &'static str {
    "network=arbitrum-sepolia,rpc=/run/c/usdc-rpc-arbitrum-sepolia,pay=0x1111111111111111111111111111111111111111,treasury=0x4444444444444444444444444444444444444444"
}
fn sol() -> &'static str {
    "network=solana-devnet,rpc=/run/c/usdc-rpc-solana-devnet,treasury=5ZWj7a1f8tWkjBESHKgrLmXshuXxqeY9SYcfbshpAqPG"
}
fn releaser() -> [&'static str; 2] {
    ["--market-usdc-releaser-file", "/run/c/usdc-releaser-key"]
}

fn without_key(extra: &[&str]) -> Vec<String> {
    let mut args = vec!["--market-currency", "usd"];
    args.extend(extra);
    args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>()
}

fn with(extra: &[&str]) -> Vec<String> {
    let mut args = without_key(extra);
    args.extend(releaser().iter().map(|s| (*s).to_string()));
    args
}

#[test]
fn usdc_takes_one_flag_per_network_of_one_mode() {
    let opts = serve_opts(
        &with(&[
            "--market-usdc",
            sol(),
            "--market-usdc",
            arb(),
            "--market-usdc",
            base(),
            "--market-ens-rpc-file",
            "/run/c/ens-rpc",
        ])
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>(),
    );
    let usdc = opts.into_market().expect("market").into_usdc();
    let keys: Vec<&str> = usdc.chains().iter().map(|c| c.network().key()).collect();
    assert_eq!(keys, ["base-sepolia", "arbitrum-sepolia", "solana-devnet"]);
    assert!(usdc.test());
    assert_eq!(usdc.payout_chain_id(), Some(84532));
    assert_eq!(*usdc.chains()[2].pay(), None);
    assert_eq!(usdc.ens_rpc_file().as_deref(), Some("/run/c/ens-rpc"));
    assert_eq!(
        usdc.releaser_file().as_deref(),
        Some("/run/c/usdc-releaser-key")
    );
}

#[test]
fn the_live_usdc_set_is_on_mainnet() {
    // The live set: every network the real boxes pay on, each on mainnet,
    // with names looked up on Ethereum itself.
    let live = serve_opts(
        &with(&[
            "--market-usdc",
            "network=solana,rpc=/run/c/usdc-rpc-solana,treasury=5ZWj7a1f8tWkjBESHKgrLmXshuXxqeY9SYcfbshpAqPG",
            "--market-usdc",
            "network=optimism,rpc=/run/c/usdc-rpc-optimism,pay=0x1111111111111111111111111111111111111111,treasury=0x4444444444444444444444444444444444444444",
            "--market-usdc",
            "network=arbitrum,rpc=/run/c/usdc-rpc-arbitrum,pay=0x1111111111111111111111111111111111111111,treasury=0x4444444444444444444444444444444444444444",
            "--market-usdc",
            "network=base,rpc=/run/c/usdc-rpc-base,pay=0x1111111111111111111111111111111111111111,treasury=0x4444444444444444444444444444444444444444",
            "--market-ens-rpc-file",
            "/run/c/ens-rpc",
        ])
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>(),
    );
    let live = live.into_market().expect("market").into_usdc();
    assert!(!live.test());
    let public = live.public();
    let ids: Vec<Option<u64>> = public.chains().iter().map(ChainPublic::chain_id).collect();
    assert_eq!(ids, [Some(8453), Some(42161), Some(10), None]);
    assert_eq!(public.solana(), Some("solana"));
    assert_eq!(public.ens_chain_id(), Some(1));
    assert_eq!(
        public.chains()[0].usdc(),
        "0x833589fcd6edb6e08f4c7c32d4f71b54bda02913"
    );
    assert_eq!(
        public.chains()[3].usdc(),
        "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v"
    );
}

#[test]
fn usdc_refuses_mixed_unknown_and_keyless_networks() {
    for bad in [
        // A live network beside a test one.
        vec!["--market-usdc", base(), "--market-usdc", "network=base,rpc=/run/c/x,pay=0x1111111111111111111111111111111111111111,treasury=0x4444444444444444444444444444444444444444"],
        // The same network twice, a network we do not know, a URL for a file.
        vec!["--market-usdc", base(), "--market-usdc", base()],
        vec!["--market-usdc", "network=polygon,rpc=/run/c/x,pay=0x1111111111111111111111111111111111111111,treasury=0x4444444444444444444444444444444444444444"],
        vec!["--market-usdc", "network=base-sepolia,rpc=https://x.example/key,pay=0x1111111111111111111111111111111111111111,treasury=0x4444444444444444444444444444444444444444"],
        // Solana's escrow is a base58 program other than the treasury, and
        // only a test network names a genesis.
        vec!["--market-usdc", "network=solana-devnet,rpc=/run/c/x,pay=0x1111111111111111111111111111111111111111,treasury=5ZWj7a1f8tWkjBESHKgrLmXshuXxqeY9SYcfbshpAqPG"],
        vec!["--market-usdc", "network=solana-devnet,rpc=/run/c/x,pay=5ZWj7a1f8tWkjBESHKgrLmXshuXxqeY9SYcfbshpAqPG,treasury=5ZWj7a1f8tWkjBESHKgrLmXshuXxqeY9SYcfbshpAqPG"],
        vec!["--market-usdc", "network=solana,rpc=/run/c/x,treasury=5ZWj7a1f8tWkjBESHKgrLmXshuXxqeY9SYcfbshpAqPG,genesis=DhAHV5FNDCT3mnxKYD4jGR9Luk9eA9TTjxHG557JT2Bm"],
        vec!["--market-usdc", "network=solana-devnet,rpc=/run/c/x,treasury=0x4444444444444444444444444444444444444444"],
        vec!["--market-usdc", "network=base-sepolia,rpc=/run/c/x,treasury=0x4444444444444444444444444444444444444444"],
        vec!["--market-usdc", "network=base-sepolia,rpc=/run/c/x,pay=0x1,treasury=0x4444444444444444444444444444444444444444,colour=red"],
        // Names without a network to pay on.
        vec!["--market-ens-rpc-file", "/run/c/ens-rpc"],
    ] {
        assert!(
            parse(serve_args(&with(&bad).iter().map(String::as_str).collect::<Vec<_>>())).is_err(),
            "{bad:?}"
        );
    }
    // An escrow, on either family, is emptied only by the releaser key;
    // Solana's direct transfers alone need none. The key is a credential
    // file.
    let parses = |args: Vec<String>| {
        parse(serve_args(
            &args.iter().map(String::as_str).collect::<Vec<_>>(),
        ))
        .is_ok()
    };
    assert!(!parses(without_key(&["--market-usdc", base()])));
    assert!(parses(without_key(&["--market-usdc", sol()])));
    let sol_escrow = format!("{},pay=LosEscrow1111111111111111111111111111111111", sol());
    assert!(!parses(without_key(&["--market-usdc", &sol_escrow])));
    assert!(parses(with(&["--market-usdc", &sol_escrow])));
    assert!(!parses(without_key(&releaser())));
    assert!(!parses(without_key(&[
        "--market-usdc",
        base(),
        "--market-usdc-releaser-file",
        "https://x.example/key",
    ])));
    // USDC prices are USDC cents.
    let mut eur: Vec<&str> = vec!["--market-usdc", base(), "--market-currency", "eur"];
    eur.extend(releaser());
    assert!(parse(serve_args(&eur)).is_err());
}
