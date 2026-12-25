//! What the market is paid in, and where a card purchase is completed.

/// Whether a text is a coin, an amount or a key the market takes.
pub struct Payment;

impl Payment {
    /// Coins other than USDC the market may take for orders.
    pub(crate) fn takes_coin(coin: &str) -> bool {
        matches!(coin, "btc" | "xmr" | "zec")
    }

    /// A euro amount: up to six digits, then at most two decimals. The edge
    /// checks the range.
    pub(crate) fn is_euros(raw: &str) -> bool {
        let (whole, cents) = raw.split_once('.').unwrap_or((raw, "0"));
        (1..=6).contains(&whole.len())
            && (1..=2).contains(&cents.len())
            && whole
                .bytes()
                .chain(cents.bytes())
                .all(|b| b.is_ascii_digit())
    }

    /// A watch-only key as a wallet exports it: an extended public key, or an
    /// output descriptor. Printable, no spaces, bounded; the edge's node
    /// checks the rest. Anything naming a private key is refused here
    /// already, so one pasted by mistake never leaves the box.
    pub(crate) fn is_watch_key(key: &str) -> bool {
        !key.is_empty()
            && key.len() <= 1024
            && key.chars().all(|c| c.is_ascii_graphic())
            && !key.contains("prv")
    }

    /// Whether a checkout link is Binance's: https on binance.com or one of
    /// its subdomains, no port, no userinfo. The edge checks the same; the
    /// box does not take the edge's word for where the owner's browser goes.
    #[must_use]
    pub fn is_binance_page(url: &str) -> bool {
        if url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
        {
            return false;
        }
        let Some(rest) = url.strip_prefix("https://") else {
            return false;
        };
        let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
        !authority.contains(['@', ':'])
            && (authority == "binance.com"
                || authority.strip_suffix(".binance.com").is_some_and(|sub| {
                    !sub.is_empty()
                        && sub
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
                }))
    }
}
