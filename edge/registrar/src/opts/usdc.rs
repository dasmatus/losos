//! `--market-usdc` and the flags around it: USDC settlement, one flag per
//! network, with the escrow's releaser key and the price sources.

use miette::{miette, Result};

use super::{arg, args_all};
use crate::coins::PriceSource;
use crate::stablecoin::{UsdcChain, UsdcOpts, NETWORKS};

impl UsdcOpts {
    /// The settlement `parse_usdc` describes, or `None` with no
    /// `--market-usdc` at all.
    pub(super) fn parse(args: &[String], currency: &str) -> Result<Option<Self>> {
        let specs = args_all(args, "--market-usdc");
        let ens = arg(args, "--market-ens-rpc-file");
        let releaser = arg(args, "--market-usdc-releaser-file");
        if specs.is_empty() {
            if ens.is_some() {
                return Err(miette!(
                    "--market-ens-rpc-file needs at least one --market-usdc"
                ));
            }
            if releaser.is_some() {
                return Err(miette!(
                    "--market-usdc-releaser-file needs at least one --market-usdc"
                ));
            }
            return Ok(None);
        }
        if currency != "usd" {
            return Err(miette!(
                "USDC settlement needs --market-currency usd; prices are USDC cents"
            ));
        }
        let mut chains: Vec<UsdcChain> = Vec::new();
        for spec in specs {
            let chain = UsdcChain::from_spec(spec, &chains)?;
            chains.push(chain);
        }
        // The table's order, not the flags': Nix passes an attribute set in
        // name order, and the first network is the one a page offers first.
        chains.sort_by_key(|c| NETWORKS.iter().position(|n| n.key() == c.network().key()));
        let ens_rpc_file = ens
            .map(|path| Self::credential("--market-ens-rpc-file", path))
            .transpose()?;
        let price_sources = Self::read_price_sources(args)?;
        let releaser_file = releaser
            .map(|path| Self::credential("--market-usdc-releaser-file", path))
            .transpose()?;
        // An escrow holds each payment until the edge releases it, so an edge
        // without the key would take payments it can never pay out.
        if releaser_file.is_none() && chains.iter().any(|c| c.pay().is_some()) {
            return Err(miette!(
                "a --market-usdc with an escrow needs --market-usdc-releaser-file: the escrow's releaser key"
            ));
        }
        Ok(Some(
            Self::build()
                .chains(chains)
                .ens_rpc_file(ens_rpc_file)
                .price_sources(price_sources)
                .releaser_file(releaser_file)
                .done(),
        ))
    }

    /// A credential file's path, refused when it looks like the URL itself.
    pub(super) fn credential(flag: &str, path: &str) -> Result<String> {
        if path.is_empty()
            || path.starts_with("http://")
            || path.starts_with("https://")
            || path.contains('\n')
        {
            return Err(miette!(
                "{flag} must be a credential file path, not the URL"
            ));
        }
        Ok(path.to_string())
    }

    /// `--market-price-sources <kraken base URL>,<CoinGecko base URL>`, or
    /// the public ones.
    fn read_price_sources(args: &[String]) -> Result<[PriceSource; 2]> {
        let Some(spec) = arg(args, "--market-price-sources") else {
            return Ok([PriceSource::kraken(), PriceSource::coingecko()]);
        };
        let (kraken, gecko) = spec.split_once(',').ok_or_else(|| {
            miette!("--market-price-sources is <kraken base URL>,<CoinGecko base URL>")
        })?;
        for url in [kraken, gecko] {
            if !(url.starts_with("https://") || url.starts_with("http://127.0.0.1")) {
                return Err(miette!(
                    "--market-price-sources takes https URLs, or http on 127.0.0.1"
                ));
            }
        }
        Ok([
            PriceSource::Kraken {
                base: kraken.to_string(),
            },
            PriceSource::CoinGecko {
                base: gecko.to_string(),
            },
        ])
    }
}
