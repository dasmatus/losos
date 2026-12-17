//! The edge's DNS zone, rendered as a master file for Knot.
//!
//! Like [`crate::config`], this is pure: the records go in, the exact bytes
//! come out, and the reconciler writes them only when they changed. Knot
//! (`services.knot` in `modules/edge.nix`) loads the file whole; a systemd
//! path unit tells it to reload when the registrar replaces it.
//!
//! What the zone carries:
//!
//! * the SOA and NS records, with the edge's addresses as glue for any name
//!   server inside the zone, and the same addresses at the apex;
//! * every whitelisted tenant hostname that falls inside the zone (so an edge
//!   whose zone is its whole `publicDomain` assigns `<name>.<domain>` itself
//!   rather than leaning on a hand-made wildcard);
//! * `<label>` for every box the market vouches for, a seller with a payout
//!   address or coin key and its box UUID ([`crate::domains::Vouched`]): the
//!   name an owner's custom domain points at;
//! * at both names of a box that bound its wallet, a TXT record with
//!   [`crate::domains::ens_record`], which ENS reads to resolve the name to
//!   the wallet. Knot signs the zone (DNSSEC), and ENS needs that;
//! * with an ECH key ([`crate::ech`]), an HTTPS record at every name above
//!   (RFC 9460, `1 . alpn="h3,h2" ech="…"`): a browser learns there that the
//!   edge speaks HTTP/3 and how to encrypt the name it asks for; except at
//!   the names of a box that ends TLS itself ([`crate::passthrough`]), which
//!   get none.
//!
//! Every name resolves to the edge, because the edge is where Traefik
//! terminates TLS and the tunnel to the box begins. A box's own address
//! never appears in public DNS.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::domains::DomainsOpts;

/// TTL of every record. Short, so a box that loses its name loses it soon.
pub const TTL: u32 = 300;

/// The zone's records, apart from SOA, NS and glue: relative owner names
/// (labels under the zone), each resolving to the edge's addresses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZoneNames {
    pub names: BTreeSet<String>,
    /// TXT records, by relative owner name; each name is in `names` too.
    pub txt: BTreeMap<String, BTreeSet<String>>,
    /// The edge's `ECHConfigList` as base64 ([`crate::ech`]): with it, every
    /// name in the zone, the apex included, gets an HTTPS record saying the
    /// edge answers HTTP/3 and HTTP/2 there and carrying the ECH key.
    pub ech: Option<String>,
    /// Names, relative like `names`, that get no HTTPS record: the boxes
    /// that end TLS themselves (`crate::passthrough`). The edge cannot hand
    /// such a box a decrypted `ClientHello`, and Traefik has no HTTP/3 to
    /// pass through, so neither `ech` nor `h3` would be true there.
    pub no_https: BTreeSet<String>,
}

impl ZoneNames {
    /// Leave the HTTPS record off `fqdn`, if it lies strictly inside `zone`.
    pub fn skip_https(&mut self, fqdn: &str, zone: &str) {
        let fqdn = fqdn.trim().trim_end_matches('.').to_ascii_lowercase();
        if let Some(rel) = fqdn.strip_suffix(&format!(".{zone}")) {
            if !rel.is_empty() {
                self.no_https.insert(rel.to_string());
            }
        }
    }

    /// Add `fqdn` if it lies strictly inside `zone`; returns whether it did.
    pub fn add_fqdn(&mut self, fqdn: &str, zone: &str) -> bool {
        let fqdn = fqdn.trim().trim_end_matches('.').to_ascii_lowercase();
        let Some(rel) = fqdn.strip_suffix(&format!(".{zone}")) else {
            return false;
        };
        if rel.is_empty() || !valid_relative(rel) {
            return false;
        }
        self.names.insert(rel.to_string());
        true
    }

    /// Add `fqdn` with a TXT record holding `text` as one character-string;
    /// returns whether it did. Text a master file cannot carry in one
    /// string (over 255 bytes, not printable ASCII) is refused.
    pub fn add_txt(&mut self, fqdn: &str, zone: &str, text: &str) -> bool {
        if text.len() > 255 || !text.bytes().all(|b| (0x20..0x7f).contains(&b)) {
            return false;
        }
        if !self.add_fqdn(fqdn, zone) {
            return false;
        }
        let fqdn = fqdn.trim().trim_end_matches('.').to_ascii_lowercase();
        let rel = fqdn[..fqdn.len() - zone.len() - 1].to_string();
        self.txt.entry(rel).or_default().insert(text.to_string());
        true
    }
}

/// `text` as a quoted character-string of a master file.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// A relative owner name a master file can carry unquoted.
fn valid_relative(rel: &str) -> bool {
    rel.split('.').all(|l| {
        !l.is_empty()
            && l.len() <= 63
            && l.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    })
}

/// Render the zone. `serial` goes into the SOA; [`next_serial`] chooses it.
#[must_use]
pub fn render(opts: &DomainsOpts, names: &ZoneNames, serial: u32) -> String {
    let zone = &opts.zone;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "; Written by losos-registrar. Do not edit: the next reconcile replaces it."
    );
    let _ = writeln!(out, "$ORIGIN {zone}.");
    let _ = writeln!(out, "$TTL {TTL}");
    let primary = opts
        .nameservers
        .first()
        .cloned()
        .unwrap_or_else(|| format!("ns1.{zone}"));
    let _ = writeln!(
        out,
        "@ IN SOA {primary}. {hm}. {serial} 3600 600 1209600 {TTL}",
        hm = opts.hostmaster.trim_end_matches('.'),
    );
    for ns in &opts.nameservers {
        let _ = writeln!(out, "@ IN NS {}.", ns.trim_end_matches('.'));
    }
    address_records(&mut out, "@", opts);
    https_record(&mut out, "@", names);

    // Glue for name servers inside the zone, then every box name. A set, so
    // a tenant hostname that happens to equal a name server is written once.
    let mut owners: BTreeSet<String> = BTreeSet::new();
    for ns in &opts.nameservers {
        let mut glue = ZoneNames::default();
        if glue.add_fqdn(ns, zone) {
            owners.extend(glue.names);
        }
    }
    owners.extend(names.names.iter().cloned());
    for owner in &owners {
        address_records(&mut out, owner, opts);
        https_record(&mut out, owner, names);
        for text in names.txt.get(owner).into_iter().flatten() {
            let _ = writeln!(out, "{owner} IN TXT {}", quoted(text));
        }
    }
    out
}

fn address_records(out: &mut String, owner: &str, opts: &DomainsOpts) {
    for a in &opts.ipv4 {
        let _ = writeln!(out, "{owner} IN A {a}");
    }
    for a in &opts.ipv6 {
        let _ = writeln!(out, "{owner} IN AAAA {a}");
    }
}

fn https_record(out: &mut String, owner: &str, names: &ZoneNames) {
    if names.no_https.contains(owner) {
        return;
    }
    if let Some(ech) = names.ech.as_deref().filter(|e| plain_base64(e)) {
        let _ = writeln!(out, "{owner} IN HTTPS 1 . alpn=\"h3,h2\" ech=\"{ech}\"");
    }
}

/// Base64 that a quoted master-file string carries as it is.
fn plain_base64(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
}

/// The serial in a zone this module rendered, if `text` is one.
#[must_use]
pub fn serial_of(text: &str) -> Option<u32> {
    let line = text.lines().find(|l| l.starts_with("@ IN SOA "))?;
    line.split_whitespace().nth(5)?.parse().ok()
}

/// Decide what to write: `None` when the zone on disk already says the same
/// thing, else the new text with a serial that is larger than the old one
/// and, where it can be, the current Unix time (Knot's own `unixtime`
/// policy), so a serial read off a resolver says when the zone last changed.
#[must_use]
pub fn next_zone(
    opts: &DomainsOpts,
    names: &ZoneNames,
    existing: Option<&str>,
    now: u64,
) -> Option<String> {
    let old = existing.and_then(serial_of);
    if let (Some(text), Some(serial)) = (existing, old) {
        if render(opts, names, serial) == text {
            return None;
        }
    }
    let now = u32::try_from(now).unwrap_or(u32::MAX);
    Some(render(opts, names, next_serial(old, now)))
}

/// Strictly larger than `old` (wrapping is not RFC 1982-safe to rely on
/// here, so it saturates), at least `now`.
#[must_use]
pub fn next_serial(old: Option<u32>, now: u32) -> u32 {
    match old {
        None => now.max(1),
        Some(o) => o.saturating_add(1).max(now),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> DomainsOpts {
        DomainsOpts {
            state_file: String::new(),
            zone: "boxes.losos.cfd".to_string(),
            zone_file: String::new(),
            nameservers: vec![
                "ns1.boxes.losos.cfd".to_string(),
                "ns.other.example".to_string(),
            ],
            hostmaster: "hostmaster.boxes.losos.cfd".to_string(),
            ipv4: vec!["203.0.113.7".parse().unwrap()],
            ipv6: vec!["2001:db8::7".parse().unwrap()],
            doh_url: String::new(),
            public_domain: "losos.cfd".to_string(),
        }
    }

    #[test]
    fn the_zone_carries_soa_ns_glue_and_one_name_per_box() {
        let mut names = ZoneNames::default();
        assert!(names.add_fqdn("3f9a1c0e7b2d4a55.boxes.losos.cfd", "boxes.losos.cfd"));
        assert!(names.add_fqdn("Mattbox.Boxes.losos.cfd.", "boxes.losos.cfd"));
        assert!(!names.add_fqdn("mattbox.losos.cfd", "boxes.losos.cfd"));
        assert!(!names.add_fqdn("boxes.losos.cfd", "boxes.losos.cfd"));
        assert!(!names.add_fqdn("evil;x.boxes.losos.cfd", "boxes.losos.cfd"));
        let z = render(&opts(), &names, 1_700_000_000);
        assert_eq!(
            z,
            "; Written by losos-registrar. Do not edit: the next reconcile replaces it.\n\
             $ORIGIN boxes.losos.cfd.\n\
             $TTL 300\n\
             @ IN SOA ns1.boxes.losos.cfd. hostmaster.boxes.losos.cfd. 1700000000 3600 600 1209600 300\n\
             @ IN NS ns1.boxes.losos.cfd.\n\
             @ IN NS ns.other.example.\n\
             @ IN A 203.0.113.7\n\
             @ IN AAAA 2001:db8::7\n\
             3f9a1c0e7b2d4a55 IN A 203.0.113.7\n\
             3f9a1c0e7b2d4a55 IN AAAA 2001:db8::7\n\
             mattbox IN A 203.0.113.7\n\
             mattbox IN AAAA 2001:db8::7\n\
             ns1 IN A 203.0.113.7\n\
             ns1 IN AAAA 2001:db8::7\n"
        );
        assert_eq!(serial_of(&z), Some(1_700_000_000));
    }

    #[test]
    fn a_bound_wallet_is_a_txt_record_at_the_name() {
        let address = "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
        let record = crate::domains::ens_record(address);
        assert_eq!(
            record,
            "ENS1 dnsname.ens.eth 0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed"
        );
        assert!(record.len() <= 255, "{}", record.len());
        let mut names = ZoneNames::default();
        assert!(names.add_txt("Mattbox.boxes.losos.cfd.", "boxes.losos.cfd", &record));
        assert!(!names.add_txt("mattbox.losos.cfd", "boxes.losos.cfd", &record));
        assert!(!names.add_txt("x.boxes.losos.cfd", "boxes.losos.cfd", &"a".repeat(256)));
        assert!(!names.add_txt("x.boxes.losos.cfd", "boxes.losos.cfd", "line\nbreak"));
        assert!(names.add_txt("q.boxes.losos.cfd", "boxes.losos.cfd", "say \"hi\" \\o/"));
        let z = render(&opts(), &names, 1);
        assert!(
            z.contains(&format!("\nmattbox IN A 203.0.113.7\nmattbox IN AAAA 2001:db8::7\nmattbox IN TXT \"{record}\"\n")),
            "{z}"
        );
        assert!(z.contains("q IN TXT \"say \\\"hi\\\" \\\\o/\"\n"), "{z}");
        assert!(!z.contains("\nx IN"), "{z}");
    }

    #[test]
    fn an_ech_key_puts_an_https_record_at_every_name() {
        let mut names = ZoneNames::default();
        names.add_fqdn("mattbox.boxes.losos.cfd", "boxes.losos.cfd");
        names.ech = Some("AEX+DQBBAQAgACA=".to_string());
        let z = render(&opts(), &names, 1);
        let https = "IN HTTPS 1 . alpn=\"h3,h2\" ech=\"AEX+DQBBAQAgACA=\"\n";
        assert!(z.contains(&format!("\n@ {https}")), "{z}");
        assert!(z.contains(&format!("\nmattbox {https}")), "{z}");
        // Anything that is not base64 is left out rather than quoted.
        names.ech = Some("x\" IN TXT \"y".to_string());
        assert!(!render(&opts(), &names, 1).contains("HTTPS"));
        names.ech = None;
        assert!(!render(&opts(), &names, 1).contains("HTTPS"));
    }

    #[test]
    fn a_box_that_ends_tls_itself_gets_no_https_record() {
        let mut names = ZoneNames::default();
        names.add_fqdn("mattbox.boxes.losos.cfd", "boxes.losos.cfd");
        names.add_fqdn("other.boxes.losos.cfd", "boxes.losos.cfd");
        names.skip_https("mattbox.boxes.losos.cfd", "boxes.losos.cfd");
        names.ech = Some("AEX+DQBBAQAgACA=".to_string());
        let z = render(&opts(), &names, 1);
        assert!(z.contains("\nother IN HTTPS "), "{z}");
        assert!(z.contains("\n@ IN HTTPS "), "{z}");
        assert!(!z.contains("\nmattbox IN HTTPS"), "{z}");
        // Its address records stay: the name still resolves to the edge.
        assert!(z.contains("\nmattbox IN A "), "{z}");
    }

    #[test]
    fn an_unchanged_zone_is_not_rewritten_and_a_changed_one_gets_a_larger_serial() {
        let o = opts();
        let mut names = ZoneNames::default();
        names.add_fqdn("a.boxes.losos.cfd", &o.zone);
        let first = next_zone(&o, &names, None, 1000).unwrap();
        assert_eq!(serial_of(&first), Some(1000));
        assert_eq!(next_zone(&o, &names, Some(&first), 5000), None);
        names.add_fqdn("b.boxes.losos.cfd", &o.zone);
        // Clock behind the old serial (two changes in one second, or a clock
        // step back): still strictly larger.
        let second = next_zone(&o, &names, Some(&first), 900).unwrap();
        assert_eq!(serial_of(&second), Some(1001));
        let third = next_zone(&o, &ZoneNames::default(), Some(&second), 7000).unwrap();
        assert_eq!(serial_of(&third), Some(7000));
        // A hand-edited file with no readable serial is replaced.
        assert!(next_zone(&o, &names, Some("garbage"), 10).is_some());
        assert_eq!(next_serial(Some(u32::MAX), 5), u32::MAX);
    }
}
