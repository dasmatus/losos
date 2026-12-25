//! Command-line parsing, exercised through the public `parse` entry point.
//!
//! `modules/edge.nix` and `modules/proxy.nix` make every flag here, so a bad
//! value is a bad NixOS option, and refusing it at boot names the flag.

use losos_registrar::opts::{parse, Mode};

#[path = "opts_parsing/storage.rs"]
mod storage;
#[path = "opts_parsing/t3code.rs"]
mod t3code;
#[path = "opts_parsing/usdc.rs"]
mod usdc;

/// Flags every `serve` invocation needs. Overrides are *prepended* by
/// [`serve_args`], and the parser takes the first occurrence of a flag, so an
/// override wins over the default below.
const SERVE_DEFAULTS: &[&str] = &[
    "--registry",
    "/var/lib/losos-registrar/registry.json",
    "--tunnel-config",
    "/etc/losos-tunnel/server.json",
    "--tenants-file",
    "/nix/store/tenants.json",
    "--port-range",
    "50000-50100",
];

fn serve_args(overrides: &[&str]) -> Vec<String> {
    std::iter::once("serve")
        .chain(overrides.iter().copied())
        .chain(SERVE_DEFAULTS.iter().copied())
        .map(str::to_string)
        .collect()
}

/// Flags every `join` invocation needs, with the same prepend-to-override
/// trick [`serve_args`] uses.
const JOIN_DEFAULTS: &[&str] = &[
    "--registrar-url",
    "https://register.losos.cfd",
    "--appliance-id",
    "mattbox-01",
    "--node-name",
    "mattbox-01",
    "--token-file",
    "/var/secrets/losos-proxy-token",
    "--out-token-file",
    "/var/secrets/losos-mesh-token",
];

fn join_args(overrides: &[&str]) -> Vec<String> {
    std::iter::once("join")
        .chain(overrides.iter().copied())
        .chain(JOIN_DEFAULTS.iter().copied())
        .map(str::to_string)
        .collect()
}

fn serve_opts(overrides: &[&str]) -> losos_registrar::opts::ServeOpts {
    match parse(serve_args(overrides)) {
        Ok(Mode::Serve(opts)) => *opts,
        Ok(_) => panic!("expected a serve mode"),
        Err(e) => panic!("expected serve args to parse: {e:?}"),
    }
}

#[test]
fn a_full_serve_invocation_parses() {
    let opts = serve_opts(&[]);
    assert_eq!(opts.port_range, (50000, 50100));
    assert_eq!(opts.listen, "127.0.0.1:8443");
    assert_eq!(opts.reconcile_interval, std::time::Duration::from_secs(15));
    assert_eq!(opts.heartbeat_ttl, std::time::Duration::from_mins(2));
}

/// The exit is off without `--exit-dir`, and with it needs the endpoint and
/// the interface's public key, the two things a peer cannot do without.
#[test]
fn the_exit_parses_and_needs_its_endpoint() {
    assert!(serve_opts(&[]).exit.is_none());
    let opts = serve_opts(&[
        "--exit-dir",
        "/var/lib/losos-registrar/exit",
        "--exit-endpoint",
        "edge.example:51820",
        "--exit-public-key-file",
        "/var/lib/losos-exit/public.key",
    ]);
    let exit = opts.exit.unwrap();
    assert_eq!(exit.subnet.1, 16);
    assert_eq!(exit.onion_port, 1080);
    assert!(exit.onion_file.is_none());
    assert!(parse(serve_args(&[
        "--exit-dir",
        "/x",
        "--exit-public-key-file",
        "/k"
    ]))
    .is_err());
    assert!(parse(serve_args(&[
        "--exit-dir",
        "/x",
        "--exit-endpoint",
        "e:1",
        "--exit-public-key-file",
        "/k",
        "--exit-subnet",
        "10.153.0.1/16",
    ]))
    .is_err());

    let args = |a: &[&str]| {
        a.iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
    };
    match parse(args(&[
        "exit-socks",
        "--peers",
        "/var/lib/losos-registrar/exit/peers.json",
    ])) {
        Ok(Mode::ExitSocks(o)) => assert_eq!(o.listen, "127.0.0.1:1081"),
        other => panic!("expected exit-socks, got {}", mode_name(&other)),
    }
}

/// An inverted range makes `alloc_port`'s `(lo..=hi)` sweep empty, so the
/// first appliance to register would be told the range is exhausted with no
/// hint that the range itself was the problem.
#[test]
fn an_inverted_port_range_is_rejected() {
    let result = parse(serve_args(&["--port-range", "50100-50000"]));
    assert!(result.is_err(), "hi < lo must not parse");
}

#[test]
fn a_port_range_starting_at_zero_is_rejected() {
    let result = parse(serve_args(&["--port-range", "0-50100"]));
    assert!(result.is_err(), "port 0 is not bindable");
}

#[test]
fn a_malformed_port_range_is_rejected() {
    for range in ["50000", "50000-", "-50100", "fifty-thousand", ""] {
        let result = parse(serve_args(&["--port-range", range]));
        assert!(result.is_err(), "{range:?} must not parse as a range");
    }
}

#[test]
fn an_equal_low_and_high_range_is_a_single_usable_port() {
    let opts = serve_opts(&["--port-range", "50000-50000"]);
    assert_eq!(opts.port_range, (50000, 50000));
}

/// Zero is never a sane value for any duration this crate parses: a zero
/// reconcile interval is a busy-loop, a zero TTL prunes every tenant on the
/// next tick, and a zero heartbeat interval floods the edge.
#[test]
fn a_zero_duration_is_rejected() {
    for flag in ["--reconcile-interval", "--heartbeat-ttl"] {
        for value in ["0", "0s", "0ms", "0m", "0h"] {
            let result = parse(serve_args(&[flag, value]));
            assert!(result.is_err(), "{flag} {value} must not parse");
        }
    }
}

/// `n * 3600` used to overflow `u64` seconds unchecked — a panic in a debug
/// build, and a silently tiny interval in a release one.
#[test]
fn an_overflowing_duration_is_rejected_not_wrapped() {
    for value in [
        "5124095576030432h",
        "18446744073709551615h",
        "999999999999999999m",
    ] {
        let result = parse(serve_args(&["--heartbeat-ttl", value]));
        assert!(result.is_err(), "{value} must be rejected, not wrapped");
    }
}

#[test]
fn duration_units_are_honoured() {
    use std::time::Duration;
    let cases = [
        ("500ms", Duration::from_millis(500)),
        ("30s", Duration::from_secs(30)),
        ("2m", Duration::from_mins(2)),
        ("1h", Duration::from_hours(1)),
        ("45", Duration::from_secs(45)),
    ];
    for (text, expected) in cases {
        let opts = serve_opts(&["--heartbeat-ttl", text]);
        assert_eq!(opts.heartbeat_ttl, expected, "parsing {text:?}");
    }
}

#[test]
fn a_missing_required_flag_is_rejected() {
    // No --registry anywhere in the argument list.
    let args: Vec<String> = ["serve", "--port-range", "50000-50100"]
        .into_iter()
        .map(str::to_string)
        .collect();
    assert!(parse(args).is_err());
}

/// The mesh flags are all optional, and an edge that omits them parses exactly
/// the argument list it always did — which is what keeps
/// `losos.edge.cluster.enable = false` a no-op on the master-proxy half.
#[test]
fn serve_without_the_mesh_flags_leaves_the_join_route_unconfigured() {
    let opts = serve_opts(&[]);
    assert!(opts.mesh_agent_token_file.is_none());
    assert!(opts.mesh_server_addr.is_none());
    assert_eq!(
        opts.compute_windows_file,
        "/var/lib/losos-registrar/compute-windows.json"
    );
}

#[test]
fn serve_parses_the_mesh_flags() {
    let opts = serve_opts(&[
        "--mesh-agent-token-file",
        "/var/secrets/losos-mesh-agent-token",
        "--mesh-server-addr",
        "https://198.51.100.7:9345",
        "--compute-windows-file",
        "/var/lib/losos-registrar/compute-windows.json",
    ]);
    assert_eq!(
        opts.mesh_agent_token_file.as_deref(),
        Some("/var/secrets/losos-mesh-agent-token")
    );
    assert_eq!(
        opts.mesh_server_addr.as_deref(),
        Some("https://198.51.100.7:9345")
    );
}

/// `--share-compute` is interpolated straight out of a Nix bool, so anything
/// other than `true`/`false` means the module emitted something it did not
/// intend — a boot-time failure naming the flag beats a silent `false` that
/// quietly stops the box contributing compute.
#[test]
fn join_rejects_a_non_boolean_share_compute() {
    for value in ["yes", "1", "True", ""] {
        assert!(
            parse(join_args(&["--share-compute", value])).is_err(),
            "--share-compute {value:?} must not parse"
        );
    }
    assert!(parse(join_args(&["--share-compute", "true"])).is_ok());
}

/// The same `HH:MM` rule lososd and the edge enforce, checked here so a bad
/// window fails at boot with the flag named rather than travelling to the edge
/// to come back as an opaque 400 on a box with no shell.
#[test]
fn join_rejects_a_window_that_is_not_hhmm() {
    for value in ["24:00", "7:00", "23:60", "23:5", "", "1:2:3", "07:00:00"] {
        assert!(
            parse(join_args(&["--window-start", value])).is_err(),
            "--window-start {value:?} must not parse"
        );
        assert!(
            parse(join_args(&["--window-end", value])).is_err(),
            "--window-end {value:?} must not parse"
        );
    }
    for value in ["00:00", "07:00", "23:59"] {
        assert!(
            parse(join_args(&["--window-start", value])).is_ok(),
            "--window-start {value:?} must parse"
        );
    }
}

#[test]
fn join_parses_its_own_flags() {
    match parse(join_args(&[
        "--share-compute",
        "true",
        "--expect-server-addr",
        "https://edge.losos.cfd:9345",
    ])) {
        Ok(Mode::Join(opts)) => {
            assert_eq!(opts.appliance_id, "mattbox-01");
            assert_eq!(opts.node_name, "mattbox-01");
            assert!(opts.share_compute);
            assert_eq!(opts.window_start, "23:00");
            assert_eq!(opts.window_end, "07:00");
            assert_eq!(
                opts.expect_server_addr.as_deref(),
                Some("https://edge.losos.cfd:9345")
            );
        }
        other => panic!("expected a join mode, got {}", mode_name(&other)),
    }
}

/// Sharing off is the default, so an `ExecStart` that omitted the flag
/// entirely cannot accidentally opt an owner into running other people's pods.
#[test]
fn join_defaults_to_not_sharing_compute() {
    match parse(join_args(&[])) {
        Ok(Mode::Join(opts)) => assert!(!opts.share_compute),
        other => panic!("expected a join mode, got {}", mode_name(&other)),
    }
}

#[test]
fn an_unknown_subcommand_is_rejected() {
    assert!(parse(vec!["frobnicate".to_string()]).is_err());
    assert!(parse(Vec::new()).is_err());
}

#[test]
fn announce_parses_its_own_flags() {
    let args: Vec<String> = [
        "announce",
        "--registrar-url",
        "https://register.losos.cfd",
        "--appliance-id",
        "mattbox",
        "--hostname",
        "mattbox.losos.cfd",
        "--token-file",
        "/var/secrets/losos-proxy-token",
        "--heartbeat-interval",
        "30s",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    match parse(args) {
        Ok(Mode::Announce(opts)) => {
            assert_eq!(opts.appliance_id, "mattbox");
            assert_eq!(opts.heartbeat_interval, std::time::Duration::from_secs(30));
        }
        other => panic!("expected an announce mode, got {}", mode_name(&other)),
    }
}

#[test]
fn passport_statement_takes_every_payout_and_check_trims_the_url() {
    use losos_registrar::opts::PassportOpts;
    let args = |a: &[&str]| {
        a.iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<String>>()
    };
    match parse(args(&[
        "passport",
        "statement",
        "--url",
        "https://e.example",
        "--edge-key",
        "ab",
        "--payout",
        "base=0x01",
        "--payout",
        "solana=So1",
    ])) {
        Ok(Mode::Passport(PassportOpts::Statement {
            url,
            edge_key,
            payouts,
            days,
        })) => {
            assert_eq!(url, "https://e.example");
            assert_eq!(edge_key, "ab");
            assert_eq!(
                payouts,
                vec![
                    ("base".to_string(), "0x01".to_string()),
                    ("solana".to_string(), "So1".to_string())
                ]
            );
            assert_eq!(days, 365);
        }
        other => panic!("expected passport statement, got {}", mode_name(&other)),
    }
    let bad_payout = args(&[
        "passport",
        "statement",
        "--url",
        "https://e.example",
        "--edge-key",
        "ab",
        "--payout",
        "base",
    ]);
    assert!(parse(bad_payout).is_err(), "a payout without = parsed");
    match parse(args(&[
        "passport",
        "check",
        "--url",
        "https://e.example/",
        "--tpm-roots",
        "r.pem",
        "--images",
        "i.json",
        "--payouts",
        "p.json",
    ])) {
        Ok(Mode::Passport(PassportOpts::Check { url, .. })) => {
            assert_eq!(url, "https://e.example");
        }
        other => panic!("expected passport check, got {}", mode_name(&other)),
    }
    assert!(
        parse(args(&["passport", "check", "--url", "https://e.example"])).is_err(),
        "check without its anchors parsed"
    );
}

#[test]
fn the_tunnel_halves_parse() {
    let args = |a: &[&str]| {
        a.iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
    };
    match parse(args(&[
        "tunnel-server",
        "--identity-dir",
        "/var/lib/losos-tunnel",
        "--config",
        "/etc/losos-tunnel/server.json",
    ])) {
        Ok(Mode::TunnelServer(o)) => {
            assert_eq!(o.listen.to_string(), "[::]:2333");
            assert_eq!(o.identity_dir.to_str(), Some("/var/lib/losos-tunnel"));
            assert_eq!(o.config.to_str(), Some("/etc/losos-tunnel/server.json"));
        }
        other => panic!("expected tunnel-server, got {}", mode_name(&other)),
    }
    match parse(args(&[
        "tunnel-server",
        "--listen",
        "0.0.0.0:7000",
        "--identity-dir",
        "d",
        "--config",
        "c",
    ])) {
        Ok(Mode::TunnelServer(o)) => assert_eq!(o.listen.to_string(), "0.0.0.0:7000"),
        other => panic!("expected tunnel-server, got {}", mode_name(&other)),
    }
    assert!(parse(args(&[
        "tunnel-server",
        "--listen",
        "nowhere",
        "--identity-dir",
        "d",
        "--config",
        "c"
    ]))
    .is_err());
    assert!(parse(args(&["tunnel-server", "--config", "c"])).is_err());
    match parse(args(&[
        "tunnel-client",
        "--config",
        "/run/losos-tunnel/client.json",
    ])) {
        Ok(Mode::TunnelClient { config }) => assert_eq!(config, "/run/losos-tunnel/client.json"),
        other => panic!("expected tunnel-client, got {}", mode_name(&other)),
    }
}

#[test]
fn ech_key_takes_the_key_file_and_the_public_name() {
    let args = |a: &[&str]| {
        a.iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
    };
    match parse(args(&[
        "ech-key",
        "--key-file",
        "/var/lib/losos-ech/ech.pem",
        "--public-name",
        "register.example.org",
    ])) {
        Ok(Mode::EchKey(o)) => {
            assert_eq!(o.key_file, "/var/lib/losos-ech/ech.pem");
            assert_eq!(o.public_name, "register.example.org");
        }
        other => panic!("expected ech-key, got {}", mode_name(&other)),
    }
    assert!(parse(args(&["ech-key", "--key-file", "/k"])).is_err());
}

fn mode_name(mode: &miette::Result<Mode>) -> &'static str {
    match mode {
        Ok(Mode::Serve(_)) => "serve",
        Ok(Mode::Announce(_)) => "announce",
        Ok(Mode::TunnelServer(_)) => "tunnel-server",
        Ok(Mode::TunnelClient { .. }) => "tunnel-client",
        Ok(Mode::Join(_)) => "join",
        Ok(Mode::Passport(_)) => "passport",
        Ok(Mode::Provision(_)) => "provision",
        Ok(Mode::Enrol(_)) => "enrol",
        Ok(Mode::ExitSocks(_)) => "exit-socks",
        Ok(Mode::EchKey(_)) => "ech-key",
        Ok(Mode::T3Secret(_)) => "t3code-secret",
        Err(_) => "error",
    }
}

const MARKET_FLAGS: &[&str] = &[
    "--market-usdc",
    "network=base-sepolia,rpc=/run/c/usdc-rpc-base-sepolia,pay=0x1111111111111111111111111111111111111111,treasury=0x4444444444444444444444444444444444444444",
    "--market-usdc-releaser-file",
    "/run/c/usdc-releaser-key",
];

#[test]
fn the_market_is_off_unless_a_usdc_network_is_given() {
    assert!(serve_opts(&[]).market.is_none());
}

#[test]
fn a_market_serve_invocation_takes_a_four_percent_cut_by_default() {
    let opts = serve_opts(MARKET_FLAGS);
    let market = opts.market.expect("market enabled");
    assert_eq!(market.fee_bps, 400);
    assert_eq!(market.currency, "usd");
    assert!(market.usdc.test(), "base-sepolia is a test network");
    assert_eq!(market.state_file, "/var/lib/losos-registrar/market.json");
    assert_eq!(market.coin_fee_limit, 1_000);
}

#[test]
fn the_coin_fee_limit_is_cents_and_bounded() {
    let mut args = vec!["--market-coin-fee-limit", "2500"];
    args.extend(MARKET_FLAGS);
    let market = serve_opts(&args).market.expect("market enabled");
    assert_eq!(market.coin_fee_limit, 2_500);
    for bad in ["ten", "-1", "100001"] {
        let mut args = vec!["--market-coin-fee-limit", bad];
        args.extend(MARKET_FLAGS);
        assert!(parse(serve_args(&args)).is_err(), "{bad}");
    }
}

#[test]
fn slots_refund_after_a_day_offline_and_take_only_held_payments_by_default() {
    let market = serve_opts(MARKET_FLAGS).market.expect("market enabled");
    assert_eq!(market.offline_refund_secs, 24 * 60 * 60);
    assert!(!market.direct_pay);

    let mut args = vec![
        "--market-offline-refund-after",
        "43200",
        "--market-direct-pay",
    ];
    args.extend(MARKET_FLAGS);
    let market = serve_opts(&args).market.expect("market enabled");
    assert_eq!(market.offline_refund_secs, 43_200);
    assert!(market.direct_pay);
    // Under a minute refunds a reboot; over a week leaves a buyer paying for
    // nothing that long.
    for bad in ["59", "604801", "a day", "-1"] {
        let mut args = vec!["--market-offline-refund-after", bad];
        args.extend(MARKET_FLAGS);
        assert!(parse(serve_args(&args)).is_err(), "{bad}");
    }
}

#[test]
fn market_flags_are_all_or_nothing_and_bounded() {
    // An escrowed network with no key to release it with must fail at boot.
    let args = &MARKET_FLAGS[..2];
    assert!(parse(serve_args(args)).is_err(), "the releaser is required");
    for (flag, bad) in [
        ("--market-fee-bps", "2001"),
        ("--market-fee-bps", "four"),
        ("--market-currency", "EUR"),
        ("--market-currency", "euro"),
        ("--market-currency", "jpy"),
        ("--market-currency", "kwd"),
        ("--market-currency", "eur"),
    ] {
        let mut args = vec![flag, bad];
        args.extend(MARKET_FLAGS);
        assert!(parse(serve_args(&args)).is_err(), "{flag} {bad}");
    }
    let mut args = vec!["--market-fee-bps", "250", "--market-currency", "usd"];
    args.extend(MARKET_FLAGS);
    let market = serve_opts(&args).market.expect("market enabled");
    assert_eq!((market.fee_bps, market.currency.as_str()), (250, "usd"));
}

#[test]
fn there_is_no_stripe_gate_subcommand() {
    let gate = ["stripe-gate", "--socket", "/run/g.sock"].map(String::from);
    assert!(parse(gate.to_vec()).is_err());
}

/// Federation flags: absent, an edge neither enrols nor relays — the shape
/// every internet-facing edge keeps; present, the uplink reads its hub from
/// a file and the client config path and cadence have defaults.
#[test]
fn federation_flags_are_off_unless_given() {
    let opts = serve_opts(&[]);
    assert!(opts.enrol_dir.is_none());
    assert!(opts.uplink.is_none());

    let opts = serve_opts(&[
        "--enrol-dir",
        "/var/lib/losos-registrar/enrolled",
        "--uplink-file",
        "/var/lib/losos-edge/uplink.json",
    ]);
    assert_eq!(
        opts.enrol_dir.as_deref(),
        Some("/var/lib/losos-registrar/enrolled")
    );
    let uplink = opts.uplink.expect("uplink on");
    assert_eq!(uplink.file, "/var/lib/losos-edge/uplink.json");
    assert_eq!(uplink.tunnel_config, "/etc/losos-tunnel/uplink.json");
    assert_eq!(uplink.interval, std::time::Duration::from_secs(30));

    let opts = serve_opts(&[
        "--uplink-file",
        "u.json",
        "--uplink-tunnel-config",
        "/tmp/up.json",
        "--uplink-interval",
        "5s",
    ]);
    let uplink = opts.uplink.expect("uplink on");
    assert_eq!(uplink.tunnel_config, "/tmp/up.json");
    assert_eq!(uplink.interval, std::time::Duration::from_secs(5));
}

#[test]
fn enrol_takes_a_dir_and_forget_one_positional_id() {
    use losos_registrar::opts::EnrolOpts;
    let args = |a: &[&str]| {
        a.iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
    };
    let enrol = |a: &[&str]| match parse(args(a)) {
        Ok(Mode::Enrol(e)) => Some(e),
        _ => None,
    };
    assert_eq!(
        enrol(&["enrol", "list", "--dir", "/var/lib/x"]),
        Some(EnrolOpts::List {
            dir: "/var/lib/x".into()
        })
    );
    for order in [
        &["enrol", "forget", "--dir", "/var/lib/x", "mattbox"][..],
        &["enrol", "forget", "mattbox", "--dir", "/var/lib/x"][..],
    ] {
        assert_eq!(
            enrol(order),
            Some(EnrolOpts::Forget {
                dir: "/var/lib/x".into(),
                id: "mattbox".into()
            })
        );
    }
    assert_eq!(
        mode_name(&parse(args(&["enrol", "forget", "--dir", "/x"]))),
        "error"
    );
    assert_eq!(mode_name(&parse(args(&["enrol", "list"]))), "error");
}

#[test]
fn the_terminal_is_off_unless_an_access_dir_is_given() {
    assert!(serve_opts(&[]).operator.is_none());
    let opts = serve_opts(&[
        "--access-dir",
        "/var/lib/losos-registrar/access",
        "--seal-credential",
        "/nix/store/x/bin/losos-seal-credential",
        "--systemd-run",
        "/nix/store/y/bin/systemd-run",
    ]);
    let op = opts.operator.expect("operator options");
    assert_eq!(op.access_dir, "/var/lib/losos-registrar/access");
    assert_eq!(op.keys_file, "/etc/losos/edge-access-keys.asc");
    assert_eq!(
        op.seal_script.as_deref(),
        Some("/nix/store/x/bin/losos-seal-credential")
    );
    assert_eq!(
        op.systemd_run.as_deref(),
        Some("/nix/store/y/bin/systemd-run")
    );
}

#[test]
fn provision_token_verbs_parse() {
    use losos_registrar::opts::{ProvisionOpts, TokenVerb};
    let verb = |args: &[&str]| {
        let all: Vec<String> = ["provision", "token"]
            .iter()
            .chain(args)
            .map(std::string::ToString::to_string)
            .collect();
        match parse(all) {
            Ok(Mode::Provision(ProvisionOpts::Token { edge, verb, .. })) => Ok((edge, verb)),
            Ok(_) => panic!("expected provision token"),
            Err(e) => Err(format!("{e}")),
        }
    };
    let (edge, create) = verb(&[
        "create",
        "--edge",
        "https://register.example.org/",
        "--name",
        "laptop",
        "--key",
        "ABCD",
    ])
    .unwrap();
    assert_eq!(edge, "https://register.example.org");
    assert_eq!(
        create,
        TokenVerb::Create {
            name: "laptop".into(),
            fingerprint: "ABCD".into(),
            scope: "full".into(),
            expires_in_days: Some(90),
        }
    );
    let (_, never) = verb(&[
        "create",
        "--edge",
        "https://e",
        "--name",
        "ci",
        "--key",
        "AB",
        "--scope",
        "read",
        "--never-expires",
    ])
    .unwrap();
    assert!(matches!(
        never,
        TokenVerb::Create {
            expires_in_days: None,
            ..
        }
    ));
    assert!(verb(&[
        "create",
        "--edge",
        "https://e",
        "--name",
        "x",
        "--key",
        "AB",
        "--scope",
        "root"
    ])
    .is_err());
    assert_eq!(
        verb(&["list", "--edge", "https://e"]).unwrap().1,
        TokenVerb::List
    );
    assert_eq!(
        verb(&["revoke", "--edge", "https://e", "0a1b2c3d"])
            .unwrap()
            .1,
        TokenVerb::Revoke {
            id: "0a1b2c3d".into()
        }
    );
    assert!(verb(&["revoke", "--edge", "https://e"]).is_err());
}

#[test]
fn monero_takes_its_wallet_service_and_node_beside_usdc() {
    const SOL: &str = "network=solana-devnet,rpc=/run/c/usdc-rpc-solana-devnet,treasury=5ZWj7a1f8tWkjBESHKgrLmXshuXxqeY9SYcfbshpAqPG";
    const XMR: [&str; 6] = [
        "--market-xmr-wallet-rpc",
        "http://127.0.0.1:18083",
        "--market-xmr-login-file",
        "/var/lib/losos-monero-wallet/rpc-login",
        "--market-xmr-daemon-rpc",
        "http://127.0.0.1:18081",
    ];
    let args = |usdc: bool, currency: &'static str, xmr: &[&'static str]| {
        let mut args = vec!["--market-currency", currency];
        if usdc {
            args.extend(["--market-usdc", SOL]);
        }
        args.extend(xmr);
        serve_args(&args)
    };
    let opts = parse(args(true, "usd", &XMR)).expect("parses");
    let Mode::Serve(opts) = opts else {
        panic!("not serve")
    };
    let xmr = opts.market.expect("market").xmr.expect("monero on");
    assert_eq!(xmr.wallet_rpc, "http://127.0.0.1:18083");
    assert_eq!(xmr.login_file, "/var/lib/losos-monero-wallet/rpc-login");
    assert_eq!(xmr.daemon_rpc, "http://127.0.0.1:18081");

    // Priced in dollars beside USDC, both endpoints required, neither with
    // a login in it.
    assert!(parse(args(false, "usd", &XMR)).is_err());
    assert!(parse(args(true, "eur", &XMR)).is_err());
    assert!(parse(args(true, "usd", &XMR[..4])).is_err());
    assert!(parse(args(true, "usd", &[XMR[0], XMR[1], XMR[4], XMR[5]])).is_err());
    let mut leaky = XMR;
    leaky[1] = "http://losos:pw@127.0.0.1:18083";
    assert!(parse(args(true, "usd", &leaky)).is_err());
}

#[test]
fn zcash_takes_mainnet_servers_of_two_operators_beside_usdc() {
    const SOL: &str = "network=solana-devnet,rpc=/run/c/usdc-rpc-solana-devnet,treasury=5ZWj7a1f8tWkjBESHKgrLmXshuXxqeY9SYcfbshpAqPG";
    const ZEC: [&str; 4] = [
        "--market-zec-server",
        "https://zec-node.cakewallet.com:443",
        "--market-zec-server",
        "https://na.zec.rocks:443",
    ];
    let args = |usdc: bool, currency: &'static str, zec: &[&'static str]| {
        let mut args = vec!["--market-currency", currency];
        if usdc {
            args.extend(["--market-usdc", SOL]);
        }
        args.extend(zec);
        serve_args(&args)
    };
    let zec_of = |args| {
        let Mode::Serve(opts) = parse(args).expect("parses") else {
            panic!("not serve")
        };
        opts.market.expect("market").zec
    };
    let zec = zec_of(args(true, "usd", &ZEC)).expect("zcash on");
    assert_eq!(
        zec.servers,
        [
            "https://zec-node.cakewallet.com:443",
            "https://na.zec.rocks:443"
        ]
    );
    // Mainnet unless a test edge names another network.
    assert_eq!(zec.network, losos_registrar::zcash::Network::Main);
    let mut regtest = ZEC.to_vec();
    regtest.extend(["--market-zec-network", "regtest"]);
    assert_eq!(
        zec_of(args(true, "usd", &regtest)).unwrap().network,
        losos_registrar::zcash::Network::Regtest
    );
    assert!(zec_of(args(true, "usd", &[])).is_none());

    // Priced in dollars beside USDC; two operators, not two servers of one;
    // no login in a URL; a network the edge knows.
    assert!(parse(args(false, "usd", &ZEC)).is_err());
    assert!(parse(args(true, "eur", &ZEC)).is_err());
    assert!(parse(args(true, "usd", &ZEC[..2])).is_err());
    let one_operator = [
        "--market-zec-server",
        "https://na.zec.rocks:443",
        "--market-zec-server",
        "https://eu.zec.rocks:443",
    ];
    assert!(parse(args(true, "usd", &one_operator)).is_err());
    let mut leaky = ZEC;
    leaky[1] = "https://user:pw@zec-node.cakewallet.com:443";
    assert!(parse(args(true, "usd", &leaky)).is_err());
    let mut unknown = ZEC.to_vec();
    unknown.extend(["--market-zec-network", "devnet"]);
    assert!(parse(args(true, "usd", &unknown)).is_err());
}

const BINANCE_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAu1SU1LfVLPHCozMxH2Mo4lgOEePzNm0tRgeLezV6ffAt0gunVTLw7onLRnrq0/IzW7yWR7QkrmBL7jTKEn5u+qKhbwKfBstIs+bMY2Zkp18gnTxKLxoS2tFczGkPLPgizskuemMghRniWaoLcyehkd3qqGElvW/VDL5AaWTg0nLVkjRo9z+40RQzuVaE8AkAFmxZzow3x+VJYKdjykkJ0iT9wCS0DRTXu269V264Vf/3jvredZiKRkgwlL9xNAwxXFg0x/XFw005UWVRIkdgcKWTjpBP2dPwVZ4WWC+9aGVd+Gyn1o0CLelf4rEjGoXbAAEgAqeGUxrcIlbjXfbcmwIDAQAB";

/// The onramp's flags, with Binance's key written to a file once.
fn onramp() -> Vec<&'static str> {
    static KEY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let key = KEY.get_or_init(|| {
        let path = std::env::temp_dir().join(format!("losos-binance-{}.pub", std::process::id()));
        let pem = format!("-----BEGIN PUBLIC KEY-----\n{BINANCE_KEY}\n-----END PUBLIC KEY-----\n");
        std::fs::write(&path, pem).unwrap();
        path.to_string_lossy().into_owned()
    });
    vec![
        "--onramp-binance-api",
        "https://api.example.binance.com",
        "--onramp-binance-client-id",
        "losos",
        "--onramp-binance-key-file",
        "/run/credentials/losos-registrar.service/binance-connect-key",
        "--onramp-binance-token-file",
        "/run/credentials/losos-registrar.service/binance-connect-token",
        "--onramp-binance-webhook-key-file",
        key,
    ]
}

const LIVE_BASE: &[&str] = &[
    "--market-usdc",
    "network=base,rpc=/run/credentials/losos-registrar.service/usdc-rpc-base,pay=0x00000000000000000000000000000000000000aa,treasury=0x00000000000000000000000000000000000000bb",
    "--market-usdc-releaser-file",
    "/run/credentials/losos-registrar.service/usdc-releaser-key",
];

#[test]
fn binances_onramp_parses_beside_usdc_on_base() {
    let args: Vec<&str> = onramp().iter().chain(LIVE_BASE).copied().collect();
    let opts = serve_opts(&args).onramp.expect("onramp on");
    assert_eq!(opts.api_url, "https://api.example.binance.com");
    assert_eq!(opts.client_id, "losos");
    assert!(opts.key_file.ends_with("/binance-connect-key"));
    assert_ne!(opts.webhook_key, [] as [u8; 0]);
    assert!(serve_opts(&[]).onramp.is_none());
}

#[test]
fn binances_onramp_needs_usdc_on_base_mainnet_and_a_real_origin() {
    // Without the market settling on Base there is nothing to deliver to.
    assert!(parse(serve_args(&onramp())).is_err());
    let test_net: Vec<&str> = onramp()
        .iter()
        .copied()
        .chain([
            "--market-usdc",
            "network=base-sepolia,rpc=/run/credentials/x/usdc-rpc,pay=0x00000000000000000000000000000000000000aa,treasury=0x00000000000000000000000000000000000000bb",
            "--market-usdc-releaser-file",
            "/run/credentials/x/usdc-releaser-key",
        ])
        .collect();
    assert!(parse(serve_args(&test_net)).is_err());
    // Plain http only to loopback; a flag without the API is a mistake.
    let mut http: Vec<&str> = onramp().iter().chain(LIVE_BASE).copied().collect();
    http[1] = "http://api.example.com";
    assert!(parse(serve_args(&http)).is_err());
    assert!(parse(serve_args(&["--onramp-binance-client-id", "losos"])).is_err());
    // Binance's key must be there and be a key.
    let mut missing: Vec<&str> = onramp().iter().chain(LIVE_BASE).copied().collect();
    missing[9] = "/nonexistent/binance.pub";
    assert!(parse(serve_args(&missing)).is_err());
    let junk = std::env::temp_dir().join(format!("losos-binance-junk-{}", std::process::id()));
    std::fs::write(&junk, "not a key\n").unwrap();
    let junk = junk.to_string_lossy().into_owned();
    let mut not_key = missing.clone();
    not_key[9] = &junk;
    assert!(parse(serve_args(&not_key)).is_err());
}
