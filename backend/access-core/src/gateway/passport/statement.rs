//! The statement a gateway's owner signs.

use alloc::string::{String, ToString};
use alloc::{collections::BTreeMap, format};
use core::fmt::Write as _;

use super::{PassportError, Payout};

/// How much a statement holds at most.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Most {
    Bytes = 4096,
    Networks = 16,
}

/// What the owner signed.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(url, edge_key, owner_payouts), take(url), build)]
pub struct Statement {
    url: String,
    /// The gateway's Ed25519 public key, 64 lower-case hex characters.
    edge_key: String,
    /// Network name to the owner's payout address there.
    owner_payouts: BTreeMap<String, String>,
    not_after: i64,
}

impl Statement {
    /// The first line of every statement.
    #[must_use]
    pub const fn heading() -> &'static str {
        "losos-gateway-passport-v1"
    }

    fn bad(why: impl Into<String>) -> PassportError {
        PassportError::Statement(why.into())
    }

    /// The text an owner signs.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = format!(
            "{}\nurl: {}\nedge-key: {}\n",
            Self::heading(),
            self.url,
            self.edge_key
        );
        for (network, address) in &self.owner_payouts {
            let _ = writeln!(out, "owner-payout {network}: {address}");
        }
        let _ = writeln!(out, "not-after: {}", self.not_after);
        out
    }

    /// Parse the exact text that was signed: just what [`Statement::render`]
    /// writes back, so no two readers see different statements in it.
    ///
    /// # Errors
    /// Why the passport does not hold.
    pub fn parse(text: &str) -> Result<Statement, PassportError> {
        if text.len() > Most::Bytes as usize {
            return Err(Self::bad("longer than a passport can be"));
        }
        let mut lines = text.lines();
        if lines.next() != Some(Self::heading()) {
            return Err(Self::bad(format!(
                "the first line must be {}",
                Self::heading()
            )));
        }
        let url = Self::read_url(lines.next())?;
        let edge_key = Self::read_edge_key(lines.next())?;
        let (owner_payouts, not_after) = Self::read_rest(lines)?;
        if owner_payouts.is_empty() || owner_payouts.len() > Most::Networks as usize {
            return Err(Self::bad(
                "name between one and sixteen owner payout addresses",
            ));
        }
        let statement = Statement {
            url,
            edge_key,
            owner_payouts,
            not_after: not_after.ok_or_else(|| Self::bad("the not-after line is missing"))?,
        };
        if statement.render() != text {
            return Err(Self::bad(
                "not in the canonical form (field order, one newline each)",
            ));
        }
        Ok(statement)
    }

    /// The statement in `text`, when it still holds at `now`.
    ///
    /// # Errors
    /// Why the passport does not hold.
    pub fn in_force(text: &str, now: i64) -> Result<Statement, PassportError> {
        let statement = Self::parse(text)?;
        if now >= statement.not_after {
            return Err(PassportError::Expired);
        }
        Ok(statement)
    }

    fn field(line: Option<&str>, key: &str) -> Result<String, PassportError> {
        line.and_then(|text| text.strip_prefix(key))
            .and_then(|text| text.strip_prefix(": "))
            .map(str::to_string)
            .ok_or_else(|| Self::bad(format!("expected the {key} line")))
    }

    fn read_url(line: Option<&str>) -> Result<String, PassportError> {
        let url = Self::field(line, "url")?;
        if !(url.starts_with("http://") || url.starts_with("https://"))
            || url.ends_with('/')
            || url.contains(char::is_whitespace)
        {
            return Err(Self::bad("the url must be http(s) with no trailing slash"));
        }
        Ok(url)
    }

    fn read_edge_key(line: Option<&str>) -> Result<String, PassportError> {
        let edge_key = Self::field(line, "edge-key")?;
        if edge_key.len() != 64
            || !edge_key
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Self::bad(
                "the edge key must be 64 lower-case hex characters",
            ));
        }
        Ok(edge_key)
    }

    /// The payout lines and the expiry.
    fn read_rest<'a>(
        lines: impl Iterator<Item = &'a str>,
    ) -> Result<(BTreeMap<String, String>, Option<i64>), PassportError> {
        let mut payouts = BTreeMap::new();
        let mut not_after = None;
        for line in lines {
            if let Some(rest) = line.strip_prefix("owner-payout ") {
                let (network, address) = rest.split_once(": ").ok_or_else(|| {
                    Self::bad("an owner-payout line needs a network and an address")
                })?;
                if !Payout::network_ok(network) || !(Payout::new(network, address)).address_ok() {
                    return Err(Self::bad(format!(
                        "not a payout address on {network}: {address}"
                    )));
                }
                let before = payouts.insert(network.to_string(), address.to_string());
                if before.is_some() {
                    return Err(Self::bad(format!("{network} is named twice")));
                }
            } else if let Some(text) = line.strip_prefix("not-after: ") {
                if not_after.is_some() {
                    return Err(Self::bad("not-after is named twice"));
                }
                let at = text.parse::<i64>();
                not_after = Some(at.map_err(|_| Self::bad("not-after is not a number"))?);
            } else {
                return Err(Self::bad(format!("an unknown line: {line}")));
            }
        }
        Ok((payouts, not_after))
    }
}
