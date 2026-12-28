//! The flags about the storage the market sells.

use super::{serve_args, serve_opts, MARKET_FLAGS};
use losos_registrar::opts::parse;
use losos_registrar::storage::Links;

#[test]
fn storage_is_reached_through_the_edges_own_tunnel() {
    let links = |given: &[&str]| {
        let args = [given, MARKET_FLAGS].concat();
        serve_opts(&args)
            .market()
            .as_ref()
            .expect("market enabled")
            .storage()
    };
    let usual = links(&[]);
    assert_eq!(usual, Links::default());
    assert_eq!(usual.ports(), (25000, 25999));
    assert_eq!(usual.tunnel(), ([127, 0, 0, 1], 2333).into());
    let moved = links(&["--market-tunnel-server", "[::]:4444"]);
    assert_eq!(moved.tunnel().port(), 4444);

    for (flag, bad) in [
        ("--market-storage-port-range", "25000"),
        ("--market-storage-port-range", "26000-25000"),
        ("--market-tunnel-server", "2333"),
    ] {
        let args = [&[flag, bad], MARKET_FLAGS].concat();
        assert!(parse(serve_args(&args)).is_err(), "{flag} {bad}");
    }
}

/// Two listeners on one port would leave one of them dead, so the edge does
/// not start.
#[test]
fn port_ranges_that_share_a_port_are_refused() {
    let with = |ports: &str| {
        let mut args = vec!["--market-storage-port-range", ports];
        args.extend(MARKET_FLAGS);
        parse(serve_args(&args))
    };
    assert!(with("25100-25199").is_ok());
    let tunnel = serve_opts(&[]).port_range();
    let shared = format!("{}-{}", tunnel.1, tunnel.1 + 9);
    let Err(why) = with(&shared) else {
        panic!("{shared} was taken");
    };
    let why = why.to_string();
    assert!(
        why.contains("--port-range") && why.contains("share a port"),
        "{why}"
    );
}
