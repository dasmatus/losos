//! Custom domains on an official edge.
//!
//! A box behind the edge is reached at the hostname the operator gave it
//! (`<name>.<publicDomain>`). This module lets its owner bring a domain of
//! their own (`cloud.example.org`) as well, and gives the box a second,
//! stable name inside a zone the edge itself serves, which is what the
//! owner's domain points at.
//!
//! # What the edge publishes, and for whom
//!
//! The edge's zone (`--dns-zone`, e.g. `boxes.losos.cfd`, rendered by
//! [`crate::zone`] and served by Knot on the edge) carries one name per box:
//! [`box_label`] of the box's UUID. That UUID is the one-way derivative of
//! the recovery code (`backend/src/boxid.rs`) that the box sends with its
//! payout address or coin key; the edge has it from its market store. The
//! name is published only while buyers can pay the box: a USDC payout
//! address its wallet signed, or a watch-only key for a coin the edge takes.
//! So every public name the edge hands out belongs to a box that trades on
//! it, and a box that does not gets no name and no custom domain.
//!
//! Neither the payout address nor the tenant id is published as such. The
//! tenant id appears only inside [`challenge_token`], a hash the owner
//! copies into their own zone.
//!
//! # Proving a domain
//!
//! The owner adds two records at their DNS provider:
//!
//! * `_losos-challenge.<domain> TXT "losos-domain-v1=<token>"`, where the
//!   token binds the domain, the box UUID and the box's tenant id. Only the
//!   box's owner can read it (it comes back on their own authenticated
//!   `/domains/list`), and it changes if any of the three changes, so a TXT
//!   record left behind by an earlier owner or another box proves nothing.
//! * `<domain> CNAME <label>.<zone>` (or, at a zone apex, A/AAAA records with
//!   the edge's addresses, which [`DomainsView::addresses`] lists).
//!
//! The reconciler looks both up over DNS-over-HTTPS ([`Doh`]) and the domain
//! goes live, i.e. gets a Traefik router and a Let's Encrypt certificate,
//! only once both are seen. Waiting for the second record too keeps Traefik
//! from asking Let's Encrypt for a name that does not reach this edge, which
//! would fail and spend the account's failed-validation allowance.
//!
//! A live domain is looked up again every [`LIVE_RECHECK_SECS`]. A record that
//! has gone away takes it offline after [`LAPSE_AFTER`] failed checks in a row
//! (one DNS hiccup must not take a website down); a box buyers can no
//! longer pay takes it offline at once, because that is local data and not
//! a guess.
//!
//! # Paying a box by its name
//!
//! A box may bind its wallet to its names ([`bind_wallet`]): the owner signs
//! [`wallet_message`] with the wallet, and the edge then publishes
//! [`ens_record`] as a TXT record at every name it holds for that box in its
//! own zone (the tenant hostname and the label). The zone is DNSSEC-signed,
//! so ENS's gasless DNS resolution (ENSIP-17: the `ENS1` record, read by the
//! DNSSEC gateway and checked on Ethereum mainnet) turns the name into that
//! address, and a wallet that sends to ENS names sends to
//! `mattbox.losos.cfd`. The edge publishes only an address whose signature
//! it has checked, and stores the signature with it. The signature shows the
//! wallet agreed; who may bind is the box, by its token (lososd asks for an
//! administrator). The zone is the edge's, so the name is only as good as the
//! edge that signs it.
//!
//! Knot answering is not a wallet finding the name: a buyer's wallet asks
//! ENS, whose gateway asks public DNS and proves the answer from the root.
//! So while a wallet is bound the reconciler asks the DNS-over-HTTPS
//! resolver for each of the box's names, as the gateway would, and records
//! what it saw ([`Published`]): `found` once the record validates, which
//! takes the parent zone delegating this one and publishing its DS.
//!
//! An owner's own domain lives in a zone the edge does not serve. The view
//! gives the owner the same record to add at their DNS provider, and the
//! reconciler reports what it finds there ([`WalletSeen`]); that never
//! decides whether the domain is routed.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::PathBuf;
use std::time::Duration;

use losos_states::State::{self, Live, Waiting};
use ring::digest::{digest, SHA256};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::fsutil::atomic_write;

/// `domains.json` holds tenant ids and domain names, nothing secret, but no
/// one else on the edge needs to read it.
const STORE_FILE_MODE: u32 = 0o600;

/// Domains one box may claim, live or waiting.
pub const MAX_PER_TENANT: usize = 5;
/// Claims the whole edge keeps. Each one costs a few DNS lookups a minute
/// while it waits, so the store is bounded like everything else here.
pub const MAX_CLAIMS: usize = 2000;
/// A claim that never went live is forgotten after a week.
pub const PENDING_TTL_SECS: u64 = 7 * 24 * 3600;
/// How often a waiting claim is looked up.
pub const PENDING_RECHECK_SECS: u64 = 30;
/// How often a live claim is looked up again.
pub const LIVE_RECHECK_SECS: u64 = 3600;
/// Failed checks in a row that take a live domain offline.
pub const LAPSE_AFTER: u32 = 3;
/// Claims looked up per reconciler pass. Each costs three DNS-over-HTTPS
/// requests; the rest wait for the next pass.
pub const CHECKS_PER_PASS: usize = 16;
/// One DNS-over-HTTPS request, end to end.
pub const DOH_TIMEOUT: Duration = Duration::from_secs(5);
/// The record the owner publishes to prove the domain is theirs.
pub const CHALLENGE_LABEL: &str = "_losos-challenge";
/// Prefix of the TXT value; bump together with [`challenge_token`]'s domain
/// separation string if the token ever changes shape.
pub const CHALLENGE_PREFIX: &str = "losos-domain-v1=";
/// Default DNS-over-HTTPS endpoint (JSON API).
pub const DEFAULT_DOH_URL: &str = "https://cloudflare-dns.com/dns-query";
/// The ENS resolver a box name's `ENS1` record names: ENS's first DNS
/// resolver, which answers the address after it for Ethereum, ABI-encoded
/// the way every wallet decodes `addr`. Its successor, `2.dnsname.ens.eth`,
/// reads per-chain `a[...]=` keys but answers a bare 20 bytes, which viem's
/// default `getEnsAddress` and ethers fail to decode, so a buyer's wallet
/// would find nothing. The box's wallet is one EOA, the same address on
/// every EVM network, so the Ethereum answer pays it on Base too.
pub const ENS_RESOLVER: &str = "dnsname.ens.eth";

/// Everything `serve --dns-zone ...` was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainsOpts {
    /// `domains.json`.
    pub state_file: String,
    /// The zone the edge is authoritative for, no trailing dot.
    pub zone: String,
    /// Where the rendered zone file goes; Knot loads it from there.
    pub zone_file: String,
    /// The zone's NS names, no trailing dot. A name inside the zone gets the
    /// edge's addresses as glue.
    pub nameservers: Vec<String>,
    /// SOA RNAME as a domain (`hostmaster.boxes.losos.cfd`).
    pub hostmaster: String,
    /// The edge's public addresses: what every box name resolves to.
    pub ipv4: Vec<Ipv4Addr>,
    pub ipv6: Vec<Ipv6Addr>,
    /// DNS-over-HTTPS (JSON) endpoint used to look the owner's records up.
    pub doh_url: String,
    /// The edge's own apex. Nobody may claim a name under it or the zone.
    pub public_domain: String,
}

impl DomainsOpts {
    /// `<label>.<zone>` for a box UUID.
    #[must_use]
    pub fn target_for(&self, box_uuid: &str) -> String {
        format!("{}.{}", box_label(box_uuid), self.zone)
    }
}

/// The name a box gets in the edge's zone: 16 hex characters of a SHA-256 of
/// its UUID. Stable for the life of the installation, short enough to type,
/// and not the UUID itself, which also sits in the market store.
#[must_use]
pub fn box_label(box_uuid: &str) -> String {
    let d = digest(
        &SHA256,
        format!("losos-box-dns-v1\n{box_uuid}\n").as_bytes(),
    );
    crate::identity::to_hex(&d.as_ref()[..8])
}

/// The value of the owner's TXT record: binds the domain, the box UUID and
/// the box's tenant id, opaque to anyone who reads the record.
#[must_use]
pub fn challenge_token(domain: &str, box_uuid: &str, tenant: &str) -> String {
    let d = digest(
        &SHA256,
        format!("losos-domain-v2\n{domain}\n{box_uuid}\n{tenant}\n").as_bytes(),
    );
    format!(
        "{CHALLENGE_PREFIX}{}",
        crate::identity::to_hex(&d.as_ref()[..16])
    )
}

/// What the box's wallet signs (`personal_sign`) to let the edge publish
/// its address at the box's names. It names the edge's zone and the box, so
/// a signature made for one edge or one box binds nothing elsewhere.
#[must_use]
pub fn wallet_message(zone: &str, tenant: &str, address: &str) -> String {
    format!("LosOS box name v1\nzone: {zone}\nbox: {tenant}\naddress: {address}\n")
}

/// The TXT record that makes a name resolve to `address` in ENS.
#[must_use]
pub fn ens_record(address: &str) -> String {
    format!("ENS1 {ENS_RESOLVER} {address}")
}

/// `fqdn`, lowercased and without a trailing dot, if it lies strictly inside
/// `zone`.
#[must_use]
pub fn in_zone(fqdn: &str, zone: &str) -> Option<String> {
    let fqdn = fqdn.trim().trim_end_matches('.').to_ascii_lowercase();
    let rel = fqdn.strip_suffix(&format!(".{zone}"))?;
    (!rel.is_empty()).then_some(fqdn)
}

/// The names the edge serves for a box in its own zone: its hostname, when
/// that lies inside the zone, and its label once buyers can pay it.
#[must_use]
pub fn box_names(
    opts: &DomainsOpts,
    hostname: Option<&str>,
    vouched: Option<&Vouched>,
) -> Vec<String> {
    let mut names: Vec<String> = hostname
        .and_then(|h| in_zone(h, &opts.zone))
        .into_iter()
        .collect();
    if let Some(v) = vouched {
        names.push(opts.target_for(&v.box_uuid));
    }
    names.dedup();
    names
}

/// Lowercase, strip one trailing dot, and check `s` is a hostname a stranger
/// may route here: ASCII letters, digits and hyphens (an internationalised
/// name in its `xn--` form), at least two labels, no label over 63, 253 in
/// all, a top-level label that is not all digits (no IP addresses), and
/// nothing under the edge's own names.
///
/// # Errors
/// A sentence for the owner.
pub fn normalize_domain(raw: &str, opts: &DomainsOpts) -> Result<String, DomainError> {
    let s = raw.trim().to_ascii_lowercase();
    let s = s.strip_suffix('.').unwrap_or(&s).to_string();
    if s.is_empty() {
        return Err(DomainError::Invalid("type a domain name"));
    }
    if !s.is_ascii() {
        return Err(DomainError::Invalid(
            "write an internationalised name in its xn-- form",
        ));
    }
    if s.len() > 253 {
        return Err(DomainError::Invalid(
            "that name is longer than 253 characters",
        ));
    }
    let labels: Vec<&str> = s.split('.').collect();
    if labels.len() < 2 {
        return Err(DomainError::Invalid(
            "use a full domain name, such as cloud.example.org",
        ));
    }
    for label in &labels {
        let ok = !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !ok {
            return Err(DomainError::Invalid(
                "a domain name has only letters, digits, hyphens and dots",
            ));
        }
    }
    if labels
        .last()
        .is_some_and(|tld| tld.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(DomainError::Invalid("an IP address is not a domain name"));
    }
    for own in [&opts.public_domain, &opts.zone] {
        if !own.is_empty() && (s == **own || s.ends_with(&format!(".{own}"))) {
            return Err(DomainError::Invalid(
                "that name belongs to the edge; use a domain of your own",
            ));
        }
    }
    Ok(s)
}

/// Why a claim is not live, as the owner should read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    /// Buyers cannot pay the box: no payout address or coin key, or none
    /// sent with its UUID.
    NoPayout,
    /// No TXT record at `_losos-challenge.<domain>`.
    TxtMissing,
    /// A TXT record is there, but not this box's token.
    TxtWrong,
    /// The domain does not resolve to this edge.
    NotPointing,
    /// Another box already has this domain live.
    TakenElsewhere,
    /// The DNS lookup itself failed; it is retried.
    LookupFailed,
}

/// What the last look at an owner's domain found of the box's wallet
/// record (the domain itself, TXT).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WalletSeen {
    /// The record names the bound address and the answer was
    /// DNSSEC-validated: ENS resolves the domain to the wallet.
    Found,
    /// The record is there, but the resolver could not validate it: the
    /// domain's zone is not signed, so ENS cannot read it.
    Unsigned,
    /// The domain is a CNAME, which can carry no other record. Only a name
    /// with A/AAAA records (a zone apex) can be paid by name.
    Cname,
    /// An `ENS1` record for another address, alone or beside the right one.
    Other,
    /// No `ENS1` record.
    Missing,
}

/// A box's wallet, bound to its names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalletBinding {
    /// `0x` + 40 lowercase hex.
    pub address: String,
    /// The `personal_sign` of [`wallet_message`] that let the edge publish it.
    pub signature: String,
    pub bound_at: u64,
}

/// One box's claim on one domain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub domain: String,
    /// The tenant (appliance id) that made the claim.
    pub tenant: String,
    pub created_at: u64,
    #[serde(default)]
    pub checked_at: Option<u64>,
    /// Set while the domain is live (routed). Cleared when it lapses.
    #[serde(default)]
    pub verified_at: Option<u64>,
    /// Failed checks in a row since the domain went live.
    #[serde(default)]
    pub failures: u32,
    #[serde(default)]
    pub txt_found: bool,
    #[serde(default)]
    pub points_here: bool,
    #[serde(default)]
    pub problem: Option<Problem>,
    /// The wallet record at the domain, looked up while the box has a
    /// wallet bound; `None` otherwise.
    #[serde(default)]
    pub wallet: Option<WalletSeen>,
}

impl Claim {
    #[must_use]
    pub fn live(&self) -> bool {
        self.verified_at.is_some()
    }

    /// Whether the reconciler should look this claim up now.
    #[must_use]
    pub fn due(&self, now: u64) -> bool {
        let every = if self.live() {
            LIVE_RECHECK_SECS
        } else {
            PENDING_RECHECK_SECS
        };
        self.checked_at
            .is_none_or(|t| now.saturating_sub(t) >= every)
    }
}

/// What public DNS showed of a box's own names ([`box_names`]) the last
/// time the edge looked, while a wallet is bound. Knot's answer proves
/// nothing to a buyer: a wallet finds the name only through a resolver that
/// validates it from the DNS root, which needs the parent zone to delegate
/// this zone and publish its DS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Published {
    /// The address the lookup looked for.
    pub address: String,
    pub checked_at: u64,
    /// Each name the lookup got an answer for. A name whose lookup failed
    /// is left out and looked up again.
    pub names: BTreeMap<String, WalletSeen>,
}

impl Published {
    /// Whether `tenant`'s names are due a look for `address`: never looked
    /// at, looked at for another address, or due again. Every name found is
    /// rechecked hourly, anything else every half minute.
    #[must_use]
    pub fn due(this: Option<&Self>, address: &str, names: &[String], now: u64) -> bool {
        let Some(p) = this else { return true };
        if p.address != address {
            return true;
        }
        let found = !names.is_empty()
            && names
                .iter()
                .all(|n| p.names.get(n) == Some(&WalletSeen::Found));
        let every = if found {
            LIVE_RECHECK_SECS
        } else {
            PENDING_RECHECK_SECS
        };
        now.saturating_sub(p.checked_at) >= every
    }
}

/// Everything persisted in `domains.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainsState {
    #[serde(default)]
    pub claims: Vec<Claim>,
    /// Bound wallets, by tenant.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub wallets: BTreeMap<String, WalletBinding>,
    /// What public DNS shows of each bound box's names, by tenant.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub published: BTreeMap<String, Published>,
}

/// A box buyers can pay, reduced to the two facts this module uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vouched {
    pub box_uuid: String,
    pub tenant: String,
}

impl Vouched {
    /// `Some` only for a seller buyers can pay (the market hands out no
    /// other) that sent a well-formed box UUID.
    #[must_use]
    pub fn from_seller(tenant: &str, seller: Option<&crate::market::Seller>) -> Option<Self> {
        let uuid = seller?.box_uuid.as_deref()?;
        crate::market::valid_box_uuid(uuid).then(|| Self {
            box_uuid: uuid.to_string(),
            tenant: tenant.to_string(),
        })
    }
}

/// DNS-over-HTTPS answers as `(owner name, type, data)`, and whether the
/// resolver validated them with DNSSEC (the AD bit).
pub type NamedAnswers = (Vec<(String, u16, String)>, bool);

/// What one DNS-over-HTTPS round found for a claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observed {
    /// TXT strings at `_losos-challenge.<domain>`, or why the lookup failed.
    pub txt: Result<Vec<String>, String>,
    /// `(type, data)` answers for the domain's A and AAAA queries, CNAME
    /// steps included, or why a lookup failed.
    pub addrs: Result<Vec<(u16, String)>, String>,
    /// TXT answers for the domain itself, as `(name, type, data)`, and
    /// whether the resolver validated them (DNSSEC's AD bit). `None` when
    /// the box has no wallet bound and nothing was asked.
    pub wallet: Option<Result<NamedAnswers, String>>,
}

/// The pure half of a check: given what DNS said, the claim's next state.
///
/// `vouched` is the box as a seller right now (`None`: buyers cannot pay it),
/// `wallet` the address bound to the box's names, `taken_elsewhere` whether
/// another tenant has this domain live.
#[must_use]
pub fn evaluate(
    claim: &Claim,
    vouched: Option<&Vouched>,
    wallet: Option<&str>,
    opts: &DomainsOpts,
    taken_elsewhere: bool,
    observed: &Observed,
    now: u64,
) -> Claim {
    let mut next = claim.clone();
    next.checked_at = Some(now);
    // Reported, never routed on: a lookup that failed keeps the last word.
    match (wallet, &observed.wallet) {
        (Some(address), Some(Ok((answers, validated)))) => {
            next.wallet = Some(wallet_seen(&claim.domain, answers, *validated, address));
        }
        (Some(_), Some(Err(_))) => {}
        _ => next.wallet = None,
    }

    let Some(v) = vouched else {
        // Local data, not a guess: offline at once.
        next.verified_at = None;
        next.failures = 0;
        next.txt_found = false;
        next.points_here = false;
        next.problem = Some(Problem::NoPayout);
        return next;
    };
    if taken_elsewhere {
        next.verified_at = None;
        next.failures = 0;
        next.problem = Some(Problem::TakenElsewhere);
        return next;
    }

    let expected = challenge_token(&claim.domain, &v.box_uuid, &v.tenant);
    let target = opts.target_for(&v.box_uuid);

    let txt = observed.txt.as_ref().map(|records| {
        if records.iter().any(|r| r.trim() == expected) {
            (true, None)
        } else if records
            .iter()
            .any(|r| r.trim().starts_with(CHALLENGE_PREFIX))
        {
            (false, Some(Problem::TxtWrong))
        } else {
            (false, Some(Problem::TxtMissing))
        }
    });
    let points = observed
        .addrs
        .as_ref()
        .map(|answers| points_here(answers, &target, opts));

    let problem = match (&txt, &points) {
        (Err(_), _) | (_, Err(_)) => Some(Problem::LookupFailed),
        (Ok((_, Some(p))), _) => Some(*p),
        (Ok((true, None)), Ok(false)) => Some(Problem::NotPointing),
        (Ok((true, None)), Ok(true)) => None,
        (Ok((false, None)), _) => Some(Problem::TxtMissing),
    };
    if let Ok((found, _)) = txt {
        next.txt_found = found;
    }
    if let Ok(p) = points {
        next.points_here = p;
    }
    next.problem = problem;

    match (problem, claim.live()) {
        (None, false) => {
            next.verified_at = Some(now);
            next.failures = 0;
        }
        (None, true) => next.failures = 0,
        (Some(_), false) => {}
        (Some(_), true) => {
            next.failures = claim.failures.saturating_add(1);
            if next.failures >= LAPSE_AFTER {
                next.verified_at = None;
                next.failures = 0;
            }
        }
    }
    next
}

/// Read the TXT answers for `domain` for the wallet record of `address`.
/// Only records owned by `domain` itself count: ENS takes the record of the
/// exact name it was asked, and a CNAME's target is another name.
#[must_use]
pub fn wallet_seen(
    domain: &str,
    answers: &[(String, u16, String)],
    validated: bool,
    address: &str,
) -> WalletSeen {
    let own = |name: &str| {
        name.trim()
            .trim_end_matches('.')
            .eq_ignore_ascii_case(domain)
    };
    if answers.iter().any(|(n, t, _)| *t == 5 && own(n)) {
        return WalletSeen::Cname;
    }
    // ENS's resolver reads only a record's first character-string, so a
    // record split across strings is judged by what that one says.
    let records: Vec<String> = answers
        .iter()
        .filter(|(n, t, _)| *t == 16 && own(n))
        .filter_map(|(_, _, data)| txt_strings(data).into_iter().next())
        .filter(|r| r.starts_with("ENS1 "))
        .collect();
    // The whole record the edge publishes, resolver and every chain: one that
    // names another resolver or sends any chain elsewhere does not pay this
    // wallet everywhere the pane says it does.
    let want = ens_record(address);
    let same = |r: &str| {
        r.split_whitespace()
            .map(str::to_ascii_lowercase)
            .eq(want.split_whitespace().map(str::to_ascii_lowercase))
    };
    // One record that pays elsewhere is enough to say so: which of two a
    // payer's resolver takes is not known here.
    if records.is_empty() {
        WalletSeen::Missing
    } else if !records.iter().all(|r| same(r)) {
        WalletSeen::Other
    } else if validated {
        WalletSeen::Found
    } else {
        WalletSeen::Unsigned
    }
}

/// Bind `address` to `tenant`'s names once `signature` proves the wallet
/// holds it. Pure; the caller persists.
///
/// # Errors
/// [`DomainError::Invalid`] for an address that is not one, or a signature
/// that is not that address's over [`wallet_message`].
pub fn bind_wallet(
    state: &DomainsState,
    opts: &DomainsOpts,
    tenant: &str,
    address: &str,
    signature: &str,
    now: u64,
) -> Result<DomainsState, DomainError> {
    let address = crate::stablecoin::normalize_address(address).ok_or(DomainError::Invalid(
        "the wallet address is not an 0x address",
    ))?;
    let message = wallet_message(&opts.zone, tenant, &address);
    match crate::stablecoin::recover_address(message.as_bytes(), signature) {
        Some(signer) if signer == address => {}
        Some(_) => {
            return Err(DomainError::Invalid(
                "the signature is not from that wallet",
            ))
        }
        None => return Err(DomainError::Invalid("the signature does not recover")),
    }
    let mut next = state.clone();
    let keep = next
        .wallets
        .get(tenant)
        .is_some_and(|w| w.address == address);
    if !keep {
        next.wallets.insert(
            tenant.to_string(),
            WalletBinding {
                address,
                signature: signature.trim().to_ascii_lowercase(),
                bound_at: now,
            },
        );
        // The domains' last word was about the old address.
        for c in next.claims.iter_mut().filter(|c| c.tenant == tenant) {
            c.wallet = None;
            c.checked_at = None;
        }
    }
    Ok(next)
}

/// Take `tenant`'s wallet off its names. Pure; nothing bound is not an
/// error.
#[must_use]
pub fn unbind_wallet(state: &DomainsState, tenant: &str) -> DomainsState {
    let mut next = state.clone();
    next.wallets.remove(tenant);
    next.published.remove(tenant);
    for c in next.claims.iter_mut().filter(|c| c.tenant == tenant) {
        c.wallet = None;
    }
    next
}

/// Whether DNS answers for the domain lead here: a CNAME step to the box's
/// target name, or an address that is one of the edge's.
#[must_use]
pub fn points_here(answers: &[(u16, String)], target: &str, opts: &DomainsOpts) -> bool {
    answers.iter().any(|(rtype, data)| {
        let data = data.trim().trim_end_matches('.').to_ascii_lowercase();
        match *rtype {
            5 => data == target,
            1 => data
                .parse::<Ipv4Addr>()
                .is_ok_and(|a| opts.ipv4.contains(&a)),
            28 => data
                .parse::<Ipv6Addr>()
                .is_ok_and(|a| opts.ipv6.contains(&a)),
            _ => false,
        }
    })
}

/// Failures of the domain routes.
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    /// The edge serves no zone, or is not official.
    #[error("custom domains are not offered by this edge")]
    Unconfigured,
    #[error("{0}")]
    Invalid(&'static str),
    #[error("{0}")]
    Conflict(&'static str),
    #[error("no such domain on this box")]
    NotFound,
    #[error("domains store: {0}")]
    Store(String),
}

impl From<std::io::Error> for DomainError {
    fn from(e: std::io::Error) -> Self {
        DomainError::Store(e.to_string())
    }
}

impl From<serde_json::Error> for DomainError {
    fn from(e: serde_json::Error) -> Self {
        DomainError::Store(e.to_string())
    }
}

/// One domain as its own box sees it, `live` or `waiting`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DomainView {
    pub domain: String,
    pub status: State,
    /// `_losos-challenge.<domain>`.
    pub txt_name: String,
    /// The TXT value to publish; `None` while buyers cannot pay the box,
    /// since the token is made from its UUID.
    pub txt_value: Option<String>,
    pub txt_found: bool,
    pub points_here: bool,
    pub problem: Option<Problem>,
    pub checked_at: Option<u64>,
    pub verified_at: Option<u64>,
    /// The wallet record at the domain, while a wallet is bound.
    pub wallet: Option<WalletSeen>,
}

/// The box's bound wallet as its owner sees it.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct WalletView {
    pub address: String,
    pub bound_at: u64,
    /// The TXT value at every name below and for the owner's own domains.
    pub record: String,
    /// What public DNS showed of each of the box's names when the edge last
    /// looked ([`Published`]); a name not looked up yet is absent.
    pub published: BTreeMap<String, WalletSeen>,
    pub published_at: Option<u64>,
}

/// `POST /domains/list`, and the answer to every change.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DomainsView {
    /// Whether this box may add a domain: buyers can pay it and it sent its
    /// UUID.
    pub eligible: bool,
    /// Why not, when not.
    pub reason: Option<Problem>,
    /// `<label>.<zone>`: what a CNAME points at. `None` until eligible.
    pub target: Option<String>,
    /// The edge's addresses, for a domain at a zone apex, where a CNAME is
    /// not allowed.
    pub addresses: Vec<String>,
    pub max_domains: usize,
    pub domains: Vec<DomainView>,
    /// The box's relay pass, on an edge with a route table
    /// (`crate::routes`); set by the handler, never by [`view`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay_pass: Option<String>,
    /// The box's id on this edge and the edge's zone: what
    /// [`wallet_message`] names.
    #[serde(rename = "box")]
    pub box_id: String,
    pub zone: String,
    /// The names the edge serves for this box in its zone ([`box_names`]),
    /// which carry the wallet record while one is bound.
    pub names: Vec<String>,
    pub wallet: Option<WalletView>,
}

/// Build a box's view. `hostname` is the box's name on the edge. Pure.
#[must_use]
pub fn view(
    state: &DomainsState,
    tenant: &str,
    hostname: Option<&str>,
    vouched: Option<&Vouched>,
    opts: &DomainsOpts,
) -> DomainsView {
    let wallet = state.wallets.get(tenant);
    let addresses = opts
        .ipv4
        .iter()
        .map(ToString::to_string)
        .chain(opts.ipv6.iter().map(ToString::to_string))
        .collect();
    let mut domains: Vec<DomainView> = state
        .claims
        .iter()
        .filter(|c| c.tenant == tenant)
        .map(|c| DomainView {
            domain: c.domain.clone(),
            status: if c.live() { Live } else { Waiting },
            txt_name: format!("{CHALLENGE_LABEL}.{}", c.domain),
            txt_value: vouched.map(|v| challenge_token(&c.domain, &v.box_uuid, &v.tenant)),
            txt_found: c.txt_found,
            points_here: c.points_here,
            problem: if vouched.is_none() {
                Some(Problem::NoPayout)
            } else {
                c.problem
            },
            checked_at: c.checked_at,
            verified_at: c.verified_at,
            wallet: wallet.and(c.wallet),
        })
        .collect();
    domains.sort_by(|a, b| a.domain.cmp(&b.domain));
    DomainsView {
        eligible: vouched.is_some(),
        reason: vouched.is_none().then_some(Problem::NoPayout),
        target: vouched.map(|v| opts.target_for(&v.box_uuid)),
        addresses,
        max_domains: MAX_PER_TENANT,
        domains,
        relay_pass: None,
        box_id: tenant.to_string(),
        zone: opts.zone.clone(),
        names: box_names(opts, hostname, vouched),
        wallet: wallet.map(|w| {
            let published = state
                .published
                .get(tenant)
                .filter(|p| p.address == w.address);
            WalletView {
                address: w.address.clone(),
                bound_at: w.bound_at,
                record: ens_record(&w.address),
                published: published.map_or_default(|p| p.names.clone()),
                published_at: published.map(|p| p.checked_at),
            }
        }),
    }
}

/// Add a claim. Pure; the caller persists.
///
/// # Errors
/// [`DomainError::Conflict`] for a full box, a full edge, or a domain another
/// box has live; nothing for a domain this box already claimed (idempotent).
pub fn add(
    state: &DomainsState,
    tenant: &str,
    domain: &str,
    now: u64,
) -> Result<DomainsState, DomainError> {
    let mut next = state.clone();
    if next
        .claims
        .iter()
        .any(|c| c.tenant == tenant && c.domain == domain)
    {
        return Ok(next);
    }
    if next
        .claims
        .iter()
        .any(|c| c.domain == domain && c.tenant != tenant && c.live())
    {
        return Err(DomainError::Conflict(
            "another box already serves that domain through this edge",
        ));
    }
    if next.claims.iter().filter(|c| c.tenant == tenant).count() >= MAX_PER_TENANT {
        return Err(DomainError::Conflict(
            "this box already has the most domains it may have; remove one first",
        ));
    }
    if next.claims.len() >= MAX_CLAIMS {
        return Err(DomainError::Conflict(
            "this edge takes no more domains right now; try again later",
        ));
    }
    next.claims.push(Claim {
        domain: domain.to_string(),
        tenant: tenant.to_string(),
        created_at: now,
        checked_at: None,
        verified_at: None,
        failures: 0,
        txt_found: false,
        points_here: false,
        problem: None,
        wallet: None,
    });
    Ok(next)
}

/// Remove a claim. Pure.
///
/// # Errors
/// [`DomainError::NotFound`] when this box has no claim on `domain`.
pub fn remove(
    state: &DomainsState,
    tenant: &str,
    domain: &str,
) -> Result<DomainsState, DomainError> {
    let mut next = state.clone();
    let before = next.claims.len();
    next.claims
        .retain(|c| !(c.tenant == tenant && c.domain == domain));
    if next.claims.len() == before {
        return Err(DomainError::NotFound);
    }
    Ok(next)
}

/// Drop claims and wallets of tenants the operator removed, and waiting claims past
/// [`PENDING_TTL_SECS`]. Pure; returns whether anything went.
pub fn prune(state: &mut DomainsState, tenant_exists: impl Fn(&str) -> bool, now: u64) -> bool {
    let before = (state.claims.len(), state.wallets.len());
    state.claims.retain(|c| {
        tenant_exists(&c.tenant)
            && (c.live() || now.saturating_sub(c.created_at) < PENDING_TTL_SECS)
    });
    state.wallets.retain(|t, _| tenant_exists(t));
    let wallets = &state.wallets;
    state
        .published
        .retain(|t, p| wallets.get(t).is_some_and(|w| w.address == p.address));
    (state.claims.len(), state.wallets.len()) != before
}

/// Live `(tenant, domain)` pairs, each domain once: if two tenants somehow
/// both hold it live (a hand-edited store), the earlier verification wins.
#[must_use]
pub fn live_routes(state: &DomainsState) -> BTreeMap<String, Vec<String>> {
    let mut winners: BTreeMap<&str, &Claim> = BTreeMap::new();
    for c in state.claims.iter().filter(|c| c.live()) {
        winners
            .entry(c.domain.as_str())
            .and_modify(|w| {
                if c.verified_at < w.verified_at {
                    *w = c;
                }
            })
            .or_insert(c);
    }
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (domain, c) in winners {
        out.entry(c.tenant.clone())
            .or_default()
            .push(domain.to_string());
    }
    out
}

/// The persisted store.
pub struct Domains {
    pub opts: DomainsOpts,
    path: PathBuf,
    state: Mutex<DomainsState>,
}

impl Domains {
    /// Open the store. Missing is empty; unparseable is an error, like the
    /// market's: starting empty would silently take every live domain down.
    ///
    /// # Errors
    /// A store that exists and does not parse.
    pub async fn open(opts: DomainsOpts) -> Result<Self, DomainError> {
        let path = PathBuf::from(&opts.state_file);
        let state = match tokio::fs::read(&path).await {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => DomainsState::default(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            opts,
            path,
            state: Mutex::new(state),
        })
    }

    pub async fn snapshot(&self) -> DomainsState {
        self.state.lock().await.clone()
    }

    /// Apply `change` to the state and make it live only once it is on disk.
    ///
    /// # Errors
    /// Whatever `change` refuses, or a failed write.
    pub async fn update<F>(&self, change: F) -> Result<DomainsState, DomainError>
    where
        F: FnOnce(&DomainsState) -> Result<DomainsState, DomainError>,
    {
        let mut live = self.state.lock().await;
        let next = change(&live)?;
        if next != *live {
            let bytes = serde_json::to_vec_pretty(&next)?;
            atomic_write(&self.path, &bytes, STORE_FILE_MODE).await?;
            *live = next.clone();
        }
        Ok(next)
    }
}

/// A DNS-over-HTTPS (JSON API) client: `GET <url>?name=<n>&type=<T>` with
/// `accept: application/dns-json`, as Cloudflare, Google and Quad9 answer it.
#[derive(Clone)]
pub struct Doh {
    client: reqwest::Client,
    url: String,
}

impl Doh {
    /// # Errors
    /// The HTTP client could not be built.
    pub fn new(url: &str) -> Result<Self, reqwest::Error> {
        Ok(Self {
            client: reqwest::Client::builder()
                .timeout(DOH_TIMEOUT)
                .user_agent(concat!("losos-registrar/", env!("CARGO_PKG_VERSION")))
                .build()?,
            url: url.trim_end_matches('/').to_string(),
        })
    }

    /// `(type, data)` for every answer. NXDOMAIN and NODATA are an empty
    /// list, not an error: "no record" is an answer.
    ///
    /// # Errors
    /// See [`Doh::query_named`].
    pub async fn query(&self, name: &str, rtype: &str) -> Result<Vec<(u16, String)>, String> {
        let (answers, _) = self.query_named(name, rtype).await?;
        Ok(answers.into_iter().map(|(_, t, d)| (t, d)).collect())
    }

    /// `(name, type, data)` for every answer, and whether the resolver
    /// validated them with DNSSEC (the AD bit).
    ///
    /// # Errors
    /// A transport failure, a non-200, a body that is not the JSON API, or a
    /// resolver status other than NOERROR/NXDOMAIN (SERVFAIL, REFUSED).
    pub async fn query_named(&self, name: &str, rtype: &str) -> Result<NamedAnswers, String> {
        let resp = self
            .client
            .get(&self.url)
            .query(&[("name", name), ("type", rtype)])
            .header("accept", "application/dns-json")
            .send()
            .await
            .map_err(|e| format!("DNS-over-HTTPS request failed: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("DNS-over-HTTPS answered {}", resp.status()));
        }
        let body: Value = resp
            .json()
            .await
            .map_err(|e| format!("DNS-over-HTTPS answer is not JSON: {e}"))?;
        parse_doh_named(&body)
    }

    /// Look up the wallet record at each of a box's own names, as ENS's
    /// gateway would. A name whose lookup failed is left out.
    pub async fn published(&self, names: &[String], address: &str) -> BTreeMap<String, WalletSeen> {
        let mut out = BTreeMap::new();
        for name in names {
            if let Ok((answers, validated)) = self.query_named(name, "TXT").await {
                out.insert(
                    name.clone(),
                    wallet_seen(name, &answers, validated, address),
                );
            }
        }
        out
    }

    /// Run the lookups one claim needs: three, and a fourth for the wallet
    /// record while the box has a wallet bound.
    pub async fn observe(&self, domain: &str, wallet: bool) -> Observed {
        let txt = self
            .query(&format!("{CHALLENGE_LABEL}.{domain}"), "TXT")
            .await
            .map(|answers| {
                answers
                    .into_iter()
                    .filter(|(t, _)| *t == 16)
                    .map(|(_, data)| txt_text(&data))
                    .collect()
            });
        let a = self.query(domain, "A").await;
        let aaaa = self.query(domain, "AAAA").await;
        let addrs = match (a, aaaa) {
            (Ok(mut a), Ok(b)) => {
                a.extend(b);
                Ok(a)
            }
            // One family answering is enough to say where the name points.
            (Ok(a), Err(_)) => Ok(a),
            (Err(_), Ok(b)) => Ok(b),
            (Err(e), Err(_)) => Err(e),
        };
        let wallet = if wallet {
            Some(self.query_named(domain, "TXT").await)
        } else {
            None
        };
        Observed { txt, addrs, wallet }
    }
}

/// Read a DNS JSON API body.
///
/// # Errors
/// See [`Doh::query`].
pub fn parse_doh(body: &Value) -> Result<Vec<(u16, String)>, String> {
    parse_doh_named(body).map(|(answers, _)| answers.into_iter().map(|(_, t, d)| (t, d)).collect())
}

/// Read a DNS JSON API body with each answer's owner name, and the AD bit.
///
/// # Errors
/// See [`Doh::query_named`].
pub fn parse_doh_named(body: &Value) -> Result<NamedAnswers, String> {
    match body.get("Status").and_then(Value::as_u64) {
        // NOERROR, NXDOMAIN
        Some(0 | 3) => {}
        Some(n) => return Err(format!("resolver status {n}")),
        None => return Err("DNS-over-HTTPS answer has no Status".to_string()),
    }
    let answers = body
        .get("Answer")
        .and_then(Value::as_array)
        .map_or_default(|answers| {
            answers
                .iter()
                .filter_map(|a| {
                    let name = a.get("name")?.as_str()?.to_string();
                    let t = u16::try_from(a.get("type")?.as_u64()?).ok()?;
                    let data = a.get("data")?.as_str()?.to_string();
                    Some((name, t, data))
                })
                .collect()
        });
    let validated = body.get("AD").and_then(Value::as_bool) == Some(true);
    Ok((answers, validated))
}

/// A TXT record's text from its presentation form: `"a" "b"` is `ab`, an
/// unquoted value is taken as is.
#[must_use]
pub fn txt_text(data: &str) -> String {
    txt_strings(data).concat()
}

/// A TXT record's character-strings from its presentation form, each on its
/// own: `"a" "b"` is `["a", "b"]`, an unquoted value is one string.
#[must_use]
pub fn txt_strings(data: &str) -> Vec<String> {
    let data = data.trim();
    if !data.starts_with('"') {
        return vec![data.to_string()];
    }
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_quote = false;
    let mut escaped = false;
    for c in data.chars() {
        if escaped {
            current.push(c);
            escaped = false;
        } else if c == '\\' && in_quote {
            escaped = true;
        } else if c == '"' {
            if in_quote {
                out.push(std::mem::take(&mut current));
            }
            in_quote = !in_quote;
        } else if in_quote {
            current.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests;
