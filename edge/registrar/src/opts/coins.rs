//! The options of the coin wallets.

use super::{arg, args_all, req};
use miette::{miette, Result};

/// The options of the coin wallets.
pub(super) struct Coins;

impl Coins {
    /// Bitcoin orders, through the edge's own node:
    // --market-btc-rpc http://127.0.0.1:8332 --market-btc-cookie-file /var/lib/bitcoind-losos/.cookie
    //
    // The cookie file is read on every call, since the node writes a new one
    // each time it starts. `--market-btc-wallet` names the watch-only wallet
    // the order addresses go into. Coin orders are quoted in US dollars and
    // paid from the same checkout as USDC, so both are required.
    pub(super) fn parse_btc(
        args: &[String],
        currency: &str,
    ) -> Result<Option<crate::bitcoin::BtcOpts>> {
        let Some(rpc) = arg(args, "--market-btc-rpc") else {
            return Ok(None);
        };
        if !crate::stablecoin::rpc_url_ok(rpc) {
            return Err(miette!(
                "bad --market-btc-rpc; expected https, or http to 127.0.0.1, with no credentials in it"
            ));
        }
        let cookie_file = req(args, "--market-btc-cookie-file")?;
        let wallet = arg(args, "--market-btc-wallet").unwrap_or(crate::bitcoin::DEFAULT_WALLET);
        if wallet.is_empty()
            || wallet.len() > 64
            || !wallet
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(miette!("bad --market-btc-wallet {wallet:?}"));
        }
        if currency != "usd" {
            return Err(miette!("--market-btc-rpc needs --market-currency usd"));
        }
        if args_all(args, "--market-usdc").is_empty() {
            return Err(miette!("--market-btc-rpc needs --market-usdc"));
        }
        Ok(Some(
            crate::bitcoin::BtcOpts::build()
                .rpc(rpc.to_string())
                .cookie_file(cookie_file.to_string())
                .wallet(wallet.to_string())
                .done(),
        ))
    }

    /// Monero orders, through the edge's own wallet service and node:
    // --market-xmr-wallet-rpc http://127.0.0.1:18083 --market-xmr-login-file /var/lib/losos-monero-wallet/rpc-login
    // --market-xmr-daemon-rpc http://127.0.0.1:18081
    //
    // The login file is the wallet service's `user:password`, read on every
    // call. Like Bitcoin, Monero is quoted in US dollars beside USDC.
    pub(super) fn parse_xmr(
        args: &[String],
        currency: &str,
    ) -> Result<Option<crate::monero::XmrOpts>> {
        let Some(wallet_rpc) = arg(args, "--market-xmr-wallet-rpc") else {
            return Ok(None);
        };
        let daemon_rpc = req(args, "--market-xmr-daemon-rpc")?;
        for (flag, url) in [
            ("--market-xmr-wallet-rpc", wallet_rpc),
            ("--market-xmr-daemon-rpc", daemon_rpc),
        ] {
            if !crate::stablecoin::rpc_url_ok(url) {
                return Err(miette!(
                    "bad {flag}; expected https, or http to 127.0.0.1, with no credentials in it"
                ));
            }
        }
        let login_file = req(args, "--market-xmr-login-file")?;
        if currency != "usd" {
            return Err(miette!(
                "--market-xmr-wallet-rpc needs --market-currency usd"
            ));
        }
        if args_all(args, "--market-usdc").is_empty() {
            return Err(miette!("--market-xmr-wallet-rpc needs --market-usdc"));
        }
        Ok(Some(
            crate::monero::XmrOpts::build()
                .wallet_rpc(wallet_rpc.to_string())
                .login_file(login_file.to_string())
                .daemon_rpc(daemon_rpc.to_string())
                .done(),
        ))
    }

    /// Shielded Zcash orders, watched through public lightwalletd servers, one
    /// `--market-zec-server` each:
    // --market-zec-server https://zec-node.cakewallet.com:443 --market-zec-server https://na.zec.rocks:443
    //
    // A payment counts once servers of two operators agree on it, so the list
    // names at least two. `--market-zec-network` is `main` unless a test edge
    // names `test` or `regtest`. Quoted in US dollars beside USDC, like Bitcoin.
    pub(super) fn parse_zec(
        args: &[String],
        currency: &str,
    ) -> Result<Option<crate::zcash::ZecOpts>> {
        let servers = args_all(args, "--market-zec-server");
        if servers.is_empty() {
            return Ok(None);
        }
        for url in &servers {
            if !crate::stablecoin::rpc_url_ok(url) {
                return Err(miette!(
                    "bad --market-zec-server {url:?}; expected https, or http to 127.0.0.1, with no credentials in it"
                ));
            }
        }
        let servers: Vec<String> = servers.iter().map(|s| (*s).to_string()).collect();
        if !crate::zcash::operators_enough(&servers) {
            return Err(miette!(
                "--market-zec-server names servers of one operator; a payment counts only when two operators agree"
            ));
        }
        let network = match arg(args, "--market-zec-network") {
            None => crate::zcash::Network::Main,
            Some(text) => crate::zcash::Network::parse(text).ok_or_else(|| {
                miette!("bad --market-zec-network {text:?}; expected main, test or regtest")
            })?,
        };
        if currency != "usd" {
            return Err(miette!("--market-zec-server needs --market-currency usd"));
        }
        if args_all(args, "--market-usdc").is_empty() {
            return Err(miette!("--market-zec-server needs --market-usdc"));
        }
        Ok(Some(crate::zcash::ZecOpts::new(servers, network)))
    }
}
