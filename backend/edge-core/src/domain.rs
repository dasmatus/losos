//! The official edge's domain: a gateway that passes every other check is
//! official only at a name that is DNSSEC-signed and carries its Encrypted
//! Client Hello key, in the HTTPS record its zone writes at every name
//! (edge/registrar/src/zone.rs).

use alloc::format;
use alloc::string::{String, ToString};
use core::net::IpAddr;
use losos_edge_path::Gateway;
use serde::Serialize;

/// What a validating lookup of a name's HTTPS record showed. The lookup is
/// `delv`'s, which validates from a trust anchor itself rather than believing
/// a resolver's AD bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct DomainCheck {
    /// The answer, or the proof that there is none, validated from a
    /// trust anchor.
    signed: bool,
    /// A validated HTTPS record carries an `ech=` key.
    ech: bool,
}

impl DomainCheck {
    /// Both hold.
    #[must_use]
    pub fn passed(self) -> bool {
        self.signed && self.ech
    }

    /// Read `delv <name> HTTPS`'s output. delv marks a validated answer
    /// `; fully validated` and a validated absence
    /// `; negative response, fully validated`; anything else (`; unsigned
    /// answer`, a resolution failure) is not signed.
    #[must_use]
    pub fn parse(out: &str) -> Self {
        let signed = out.lines().map(str::trim).any(|line| {
            line.starts_with(';')
                && line.ends_with("fully validated")
                && !line.contains("not fully validated")
        });
        let ech = signed
            && out.lines().map(str::trim).any(|line| {
                !line.starts_with(';')
                    && line.split_whitespace().nth(3) == Some("HTTPS")
                    && line.contains("ech=")
            });
        DomainCheck { signed, ech }
    }

    /// The DNS name an edge's URL is at: its host without a port, lower case.
    /// `None` for a plain `http://` URL, an address, or a name with no dot,
    /// none of which can carry a signed record.
    #[must_use]
    pub fn name_of(url: &str) -> Option<String> {
        let rest = url.strip_prefix("https://")?;
        let host = rest.split('/').next().unwrap_or(rest);
        if host.starts_with('[') {
            return None;
        }
        let name = host
            .split(':')
            .next()
            .unwrap_or(host)
            .trim_end_matches('.')
            .to_ascii_lowercase();
        let label_ok = |label: &str| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        };
        let ok = name.len() <= 253
            && name.contains('.')
            && name.parse::<IpAddr>().is_err()
            && name.split('.').all(label_ok);
        ok.then_some(name)
    }

    /// Hold a trusted gateway to its domain: `check` must find its `https://`
    /// name signed and with an ECH key. Anything else is refused, not
    /// disabled: a DS record that is not published yet is the operator's to
    /// fix, and the next scan asks again.
    pub fn hold(
        url: &str,
        gateway: Option<Gateway>,
        check: impl FnOnce(&str) -> Self,
    ) -> Option<Gateway> {
        if !matches!(gateway, Some(Gateway::Trusted { .. })) {
            return gateway;
        }
        let refused = |code: &str, reason: String| {
            Some(Gateway::Refused {
                code: code.to_string(),
                reason,
            })
        };
        let Some(name) = Self::name_of(url) else {
            return refused(
                "domainNotHttps",
                format!("an official edge is reached at an https:// name, and {url} is not one"),
            );
        };
        let found = check(&name);
        if !found.signed {
            return refused(
                "domainUnsigned",
                format!("{name} does not validate under DNSSEC"),
            );
        }
        if !found.ech {
            return refused(
                "domainNoEch",
                format!("{name} has no signed HTTPS record with an Encrypted Client Hello key"),
            );
        }
        gateway
    }
}
