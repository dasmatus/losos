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
mod tests {
    use super::*;

    const UUID: &str = "0b1c2d3e-4f50-4617-8899-aabbccddeeff";

    fn opts() -> DomainsOpts {
        DomainsOpts {
            state_file: "/x/domains.json".to_string(),
            zone: "boxes.losos.cfd".to_string(),
            zone_file: "/x/zone".to_string(),
            nameservers: vec!["ns1.boxes.losos.cfd".to_string()],
            hostmaster: "hostmaster.boxes.losos.cfd".to_string(),
            ipv4: vec!["203.0.113.7".parse().unwrap()],
            ipv6: vec!["2001:db8::7".parse().unwrap()],
            doh_url: DEFAULT_DOH_URL.to_string(),
            public_domain: "losos.cfd".to_string(),
        }
    }

    fn vouched() -> Vouched {
        Vouched {
            box_uuid: UUID.to_string(),
            tenant: "a".to_string(),
        }
    }

    fn claim(domain: &str, tenant: &str) -> Claim {
        add(&DomainsState::default(), tenant, domain, 100)
            .unwrap()
            .claims
            .remove(0)
    }

    fn good(o: &DomainsOpts, domain: &str) -> Observed {
        Observed {
            txt: Ok(vec![challenge_token(domain, UUID, "a")]),
            addrs: Ok(vec![
                (5, format!("{}.", o.target_for(UUID))),
                (1, "203.0.113.7".to_string()),
            ]),
            wallet: None,
        }
    }

    /// A wallet's key, its address and its signature of the binding.
    fn wallet(tenant: &str) -> (String, String) {
        let secret = [7u8; 32];
        let key = k256::ecdsa::SigningKey::from_bytes((&secret).into()).unwrap();
        let address = crate::stablecoin::address_of(key.verifying_key());
        let message = wallet_message("boxes.losos.cfd", tenant, &address);
        let signature = crate::stablecoin::sign_personal(&secret, message.as_bytes());
        (address, signature)
    }

    #[test]
    fn a_wallet_binds_only_with_its_own_signature_for_this_box_and_edge() {
        let o = opts();
        let (address, signature) = wallet("mattbox");
        let s = bind_wallet(
            &DomainsState::default(),
            &o,
            "mattbox",
            &address.to_uppercase().replace("0X", "0x"),
            &signature,
            5,
        )
        .unwrap();
        let w = &s.wallets["mattbox"];
        assert_eq!(w.address, address);
        assert_eq!(w.bound_at, 5);
        // Binding the same address again keeps the first time.
        let again = bind_wallet(&s, &o, "mattbox", &address, &signature, 9).unwrap();
        assert_eq!(again.wallets["mattbox"].bound_at, 5);

        // The same signature binds no other box, and no other edge's zone.
        assert!(matches!(
            bind_wallet(
                &DomainsState::default(),
                &o,
                "otherbox",
                &address,
                &signature,
                5
            ),
            Err(DomainError::Invalid(_))
        ));
        let elsewhere = DomainsOpts {
            zone: "boxes.other.example".to_string(),
            ..opts()
        };
        assert!(bind_wallet(
            &DomainsState::default(),
            &elsewhere,
            "mattbox",
            &address,
            &signature,
            5
        )
        .is_err());
        // Nor another address, nor garbage.
        assert!(bind_wallet(
            &DomainsState::default(),
            &o,
            "mattbox",
            "0x1111111111111111111111111111111111111111",
            &signature,
            5
        )
        .is_err());
        assert!(bind_wallet(
            &DomainsState::default(),
            &o,
            "mattbox",
            "mattbox.eth",
            &signature,
            5
        )
        .is_err());
        assert!(bind_wallet(&DomainsState::default(), &o, "mattbox", &address, "0x00", 5).is_err());

        let gone = unbind_wallet(&s, "mattbox");
        assert!(gone.wallets.is_empty());
        assert_eq!(unbind_wallet(&gone, "mattbox"), gone);
    }

    #[test]
    fn the_view_names_the_box_and_its_wallet() {
        let o = opts();
        let (address, signature) = wallet("mattbox");
        let s = DomainsState::default();
        let v = view(&s, "mattbox", Some("Mattbox.boxes.losos.cfd"), None, &o);
        assert_eq!(v.box_id, "mattbox");
        assert_eq!(v.zone, "boxes.losos.cfd");
        assert_eq!(v.names, vec!["mattbox.boxes.losos.cfd".to_string()]);
        assert_eq!(v.wallet, None);
        // A hostname outside the zone is not the edge's to sign for; the
        // label joins once buyers can pay it.
        let v = view(
            &s,
            "mattbox",
            Some("mattbox.losos.cfd"),
            Some(&vouched()),
            &o,
        );
        assert_eq!(v.names, vec![o.target_for(UUID)]);

        let s = bind_wallet(&s, &o, "mattbox", &address, &signature, 5).unwrap();
        let s = add(&s, "mattbox", "cloud.example.org", 6).unwrap();
        let v = view(&s, "mattbox", None, None, &o);
        let w = v.wallet.unwrap();
        assert_eq!(w.address, address);
        assert_eq!(w.record, ens_record(&address));
        let json = serde_json::to_value(view(&s, "mattbox", None, None, &o)).unwrap();
        assert_eq!(json["box"], "mattbox");
        assert!(json.get("box_id").is_none());
        // Another box sees none of it.
        assert_eq!(view(&s, "otherbox", None, None, &o).wallet, None);
        // Removed tenants lose their wallet with their claims.
        let mut pruned = s.clone();
        assert!(prune(&mut pruned, |t| t != "mattbox", 7));
        assert!(pruned.wallets.is_empty() && pruned.claims.is_empty());
    }

    #[test]
    fn the_wallet_record_at_an_owners_domain_is_read_as_ens_reads_it() {
        let a = "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
        let txt = |name: &str, text: &str| (name.to_string(), 16, format!("\"{text}\""));
        let record = ens_record(a);
        let d = "example.org";
        assert_eq!(
            wallet_seen(d, &[txt("example.org.", &record)], true, a),
            WalletSeen::Found
        );
        assert_eq!(
            wallet_seen(d, &[txt("Example.org", &record.to_uppercase())], true, a),
            WalletSeen::Found
        );
        assert_eq!(
            wallet_seen(d, &[txt("example.org", &record)], false, a),
            WalletSeen::Unsigned
        );
        assert_eq!(
            wallet_seen(d, &[txt("example.org", "v=spf1 -all")], true, a),
            WalletSeen::Missing
        );
        assert_eq!(wallet_seen(d, &[], true, a), WalletSeen::Missing);
        assert_eq!(
            wallet_seen(
                d,
                &[txt(
                    "example.org",
                    &ens_record("0x1111111111111111111111111111111111111111")
                )],
                true,
                a
            ),
            WalletSeen::Other
        );
        // The right address is not enough: another resolver, or one whose
        // answer wallets cannot decode, does not pay this wallet.
        for wrong in [
            record.replace(ENS_RESOLVER, "nonexistent.invalid"),
            format!("ENS1 2.dnsname.ens.eth a[60]={a}"),
            format!("{record} extra"),
        ] {
            assert_eq!(
                wallet_seen(d, &[txt("example.org", &wrong)], true, a),
                WalletSeen::Other,
                "{wrong}"
            );
            // Nor does it pay beside the right record, in either order.
            let both = [record.as_str(), &wrong, &record].map(|text| txt(d, text));
            assert_eq!(wallet_seen(d, &both[..2], true, a), WalletSeen::Other);
            assert_eq!(wallet_seen(d, &both[1..], true, a), WalletSeen::Other);
        }
        // ENS reads the first character-string only: the record split after
        // the resolver names no address to it.
        let (head, tail) = record.split_at("ENS1 dnsname.ens.eth ".len());
        let split = (d.to_string(), 16, format!("\"{head}\" \"{tail}\""));
        assert_eq!(wallet_seen(d, &[split], true, a), WalletSeen::Other);
        // A CNAME's target carrying the record is not the domain carrying it.
        let cname = [
            (d.to_string(), 5, "abc.boxes.losos.cfd.".to_string()),
            txt("abc.boxes.losos.cfd", &record),
        ];
        assert_eq!(wallet_seen(d, &cname, true, a), WalletSeen::Cname);
        assert_eq!(wallet_seen(d, &cname[1..], true, a), WalletSeen::Missing);
    }

    #[test]
    fn a_domain_check_reports_the_wallet_record_without_routing_on_it() {
        let o = opts();
        let v = vouched();
        let a = "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
        let c = claim("cloud.example.org", "a");
        let mut seen = good(&o, "cloud.example.org");
        seen.wallet = Some(Ok((
            vec![("cloud.example.org".to_string(), 16, ens_record(a))],
            true,
        )));
        let live = evaluate(&c, Some(&v), Some(a), &o, false, &seen, 200);
        assert!(live.live());
        assert_eq!(live.wallet, Some(WalletSeen::Found));
        // A failed lookup keeps the last word; no wallet clears it.
        seen.wallet = Some(Err("timeout".into()));
        assert_eq!(
            evaluate(&live, Some(&v), Some(a), &o, false, &seen, 300).wallet,
            Some(WalletSeen::Found)
        );
        seen.wallet = None;
        assert_eq!(
            evaluate(&live, Some(&v), None, &o, false, &seen, 300).wallet,
            None
        );
        // The record missing never takes the domain down.
        seen.wallet = Some(Ok((Vec::new(), true)));
        let still = evaluate(&live, Some(&v), Some(a), &o, false, &seen, 400);
        assert!(still.live());
        assert_eq!(still.wallet, Some(WalletSeen::Missing));
    }

    #[test]
    fn doh_answers_carry_their_names_and_the_ad_bit() {
        let body = serde_json::json!({
            "Status": 0, "AD": true,
            "Answer": [{"name": "example.org.", "type": 16, "TTL": 300, "data": "\"ENS1 x\""}]
        });
        assert_eq!(
            parse_doh_named(&body).unwrap(),
            (
                vec![("example.org.".to_string(), 16, "\"ENS1 x\"".to_string())],
                true
            )
        );
        assert!(
            !parse_doh_named(&serde_json::json!({"Status": 3}))
                .unwrap()
                .1
        );
    }

    #[test]
    fn the_label_is_stable_short_and_not_the_uuid() {
        let l = box_label(UUID);
        assert_eq!(l.len(), 16);
        assert_eq!(l, box_label(UUID));
        assert!(!UUID.contains(&l));
        assert_ne!(l, box_label("0b1c2d3e-4f50-4617-8899-aabbccddeef0"));
        assert!(l.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn the_token_binds_domain_box_and_tenant() {
        let t = challenge_token("cloud.example.org", UUID, "tenant-1");
        assert!(t.starts_with(CHALLENGE_PREFIX));
        assert_eq!(t.len(), CHALLENGE_PREFIX.len() + 32);
        assert!(!t.contains("tenant-1"));
        assert_ne!(t, challenge_token("www.example.org", UUID, "tenant-1"));
        assert_ne!(t, challenge_token("cloud.example.org", UUID, "tenant-2"));
        assert_ne!(
            t,
            challenge_token(
                "cloud.example.org",
                "0b1c2d3e-4f50-4617-8899-aabbccddeef0",
                "tenant-1"
            )
        );
    }

    #[test]
    fn domain_names_are_normalised_and_checked() {
        let o = opts();
        assert_eq!(
            normalize_domain(" Cloud.Example.ORG. ", &o).unwrap(),
            "cloud.example.org"
        );
        assert_eq!(normalize_domain("example.org", &o).unwrap(), "example.org");
        assert_eq!(
            normalize_domain("xn--bcher-kva.example", &o).unwrap(),
            "xn--bcher-kva.example"
        );
        for bad in [
            "",
            "localhost",
            "büecher.example",
            "-a.example.org",
            "a-.example.org",
            "a..example.org",
            "a_b.example.org",
            "*.example.org",
            "10.0.0.1",
            "a.example.org/path",
            "mattbox.losos.cfd",
            "losos.cfd",
            "x.boxes.losos.cfd",
        ] {
            assert!(normalize_domain(bad, &o).is_err(), "{bad:?} was accepted");
        }
        let long = format!("{}.org", "a".repeat(64));
        assert!(normalize_domain(&long, &o).is_err());
    }

    #[test]
    fn a_domain_goes_live_only_with_both_records_and_a_ready_account() {
        let o = opts();
        let c = claim("cloud.example.org", "mattbox");
        let v = vouched();

        let live = evaluate(
            &c,
            Some(&v),
            None,
            &o,
            false,
            &good(&o, "cloud.example.org"),
            200,
        );
        assert_eq!(live.verified_at, Some(200));
        assert_eq!(live.problem, None);
        assert!(live.txt_found && live.points_here);

        let no_cname = Observed {
            addrs: Ok(vec![(1, "198.51.100.1".to_string())]),
            ..good(&o, "cloud.example.org")
        };
        let w = evaluate(&c, Some(&v), None, &o, false, &no_cname, 200);
        assert_eq!(w.verified_at, None);
        assert_eq!(w.problem, Some(Problem::NotPointing));
        assert!(w.txt_found);

        let no_txt = Observed {
            txt: Ok(vec!["v=spf1 -all".to_string()]),
            ..good(&o, "cloud.example.org")
        };
        let w = evaluate(&c, Some(&v), None, &o, false, &no_txt, 200);
        assert_eq!(w.problem, Some(Problem::TxtMissing));

        // Another box's token, or this box's for another domain, is wrong.
        let other = Observed {
            txt: Ok(vec![challenge_token(
                "cloud.example.org",
                UUID,
                "tenant-other",
            )]),
            ..good(&o, "cloud.example.org")
        };
        let w = evaluate(&c, Some(&v), None, &o, false, &other, 200);
        assert_eq!(w.problem, Some(Problem::TxtWrong));
        assert_eq!(w.verified_at, None);

        let w = evaluate(
            &c,
            None,
            None,
            &o,
            false,
            &good(&o, "cloud.example.org"),
            200,
        );
        assert_eq!(w.problem, Some(Problem::NoPayout));
        assert_eq!(w.verified_at, None);

        let w = evaluate(
            &c,
            Some(&v),
            None,
            &o,
            true,
            &good(&o, "cloud.example.org"),
            200,
        );
        assert_eq!(w.problem, Some(Problem::TakenElsewhere));
    }

    #[test]
    fn an_apex_with_the_edge_address_counts_as_pointing() {
        let o = opts();
        assert!(points_here(&[(1, "203.0.113.7".into())], "x", &o));
        assert!(points_here(&[(28, "2001:db8::7".into())], "x", &o));
        assert!(!points_here(&[(1, "203.0.113.8".into())], "x", &o));
        assert!(points_here(&[(5, "X.".into())], "x", &o));
        assert!(!points_here(&[(16, "203.0.113.7".into())], "x", &o));
    }

    #[test]
    fn a_live_domain_survives_two_bad_lookups_and_lapses_on_the_third() {
        let o = opts();
        let v = vouched();
        let c = evaluate(
            &claim("cloud.example.org", "mattbox"),
            Some(&v),
            None,
            &o,
            false,
            &good(&o, "cloud.example.org"),
            200,
        );
        let gone = Observed {
            txt: Ok(vec![]),
            addrs: Err("timeout".into()),
            wallet: None,
        };
        let c1 = evaluate(&c, Some(&v), None, &o, false, &gone, 300);
        assert!(c1.live() && c1.failures == 1);
        assert_eq!(c1.problem, Some(Problem::LookupFailed));
        let c2 = evaluate(&c1, Some(&v), None, &o, false, &gone, 400);
        assert!(c2.live() && c2.failures == 2);
        // A good answer in between resets the count.
        let back = evaluate(
            &c2,
            Some(&v),
            None,
            &o,
            false,
            &good(&o, "cloud.example.org"),
            450,
        );
        assert!(back.live() && back.failures == 0);
        let c3 = evaluate(
            &evaluate(&c2, Some(&v), None, &o, false, &gone, 500),
            Some(&v),
            None,
            &o,
            false,
            &gone,
            600,
        );
        assert!(!c3.live());
        // No longer payable: offline at once, no grace.
        let s = evaluate(
            &c,
            None,
            None,
            &o,
            false,
            &good(&o, "cloud.example.org"),
            300,
        );
        assert!(!s.live());
    }

    #[test]
    fn claims_are_bounded_and_a_live_domain_is_not_taken_twice() {
        let mut s = DomainsState::default();
        for i in 0..MAX_PER_TENANT {
            s = add(&s, "a", &format!("d{i}.example.org"), 1).unwrap();
        }
        assert!(matches!(
            add(&s, "a", "more.example.org", 1),
            Err(DomainError::Conflict(_))
        ));
        // Idempotent for the same box.
        assert_eq!(add(&s, "a", "d0.example.org", 2).unwrap(), s);
        // Waiting claims do not block another box; a live one does.
        let s = add(&s, "b", "d0.example.org", 3).unwrap();
        let mut s2 = s.clone();
        s2.claims[0].verified_at = Some(5);
        assert!(matches!(
            add(&s2, "c", "d0.example.org", 6),
            Err(DomainError::Conflict(_))
        ));
        assert!(matches!(
            remove(&s, "c", "d0.example.org"),
            Err(DomainError::NotFound)
        ));
        let s3 = remove(&s, "b", "d0.example.org").unwrap();
        assert_eq!(s3.claims.len(), MAX_PER_TENANT);
    }

    #[test]
    fn stale_claims_and_removed_tenants_are_pruned() {
        let mut s = add(&DomainsState::default(), "a", "x.example.org", 0).unwrap();
        s = add(&s, "gone", "y.example.org", 0).unwrap();
        s = add(&s, "a", "z.example.org", 0).unwrap();
        s.claims[2].verified_at = Some(1);
        assert!(prune(&mut s, |t| t == "a", PENDING_TTL_SECS + 1));
        let left: Vec<&str> = s.claims.iter().map(|c| c.domain.as_str()).collect();
        assert_eq!(left, ["z.example.org"]);
    }

    #[test]
    fn live_routes_give_each_domain_to_one_tenant() {
        let mut s = add(&DomainsState::default(), "a", "x.example.org", 0).unwrap();
        s = add(&s, "b", "x.example.org", 0).unwrap();
        s = add(&s, "b", "y.example.org", 0).unwrap();
        s.claims[0].verified_at = Some(20);
        s.claims[1].verified_at = Some(10);
        s.claims[2].verified_at = Some(30);
        let r = live_routes(&s);
        assert_eq!(r.get("a"), None);
        assert_eq!(
            r.get("b").unwrap(),
            &vec!["x.example.org".to_string(), "y.example.org".to_string()]
        );
    }

    #[test]
    fn the_view_hides_the_token_until_buyers_can_pay() {
        let o = opts();
        let s = add(&DomainsState::default(), "a", "x.example.org", 0).unwrap();
        let v = view(&s, "a", None, None, &o);
        assert!(!v.eligible);
        assert_eq!(v.reason, Some(Problem::NoPayout));
        assert_eq!(v.target, None);
        assert_eq!(v.domains[0].txt_value, None);
        assert_eq!(v.domains[0].txt_name, "_losos-challenge.x.example.org");
        let v = view(&s, "a", None, Some(&vouched()), &o);
        assert!(v.eligible);
        assert_eq!(v.target.as_deref(), Some(o.target_for(UUID).as_str()));
        assert_eq!(
            v.domains[0].txt_value.as_deref(),
            Some(challenge_token("x.example.org", UUID, "a").as_str())
        );
        assert_eq!(v.addresses, ["203.0.113.7", "2001:db8::7"]);
        assert_eq!(view(&s, "b", None, Some(&vouched()), &o).domains.len(), 0);
    }

    #[test]
    fn doh_answers_are_read_with_nxdomain_as_empty() {
        let body = serde_json::json!({
            "Status": 0,
            "Answer": [
                {"name": "cloud.example.org", "type": 5, "TTL": 300, "data": "abc.boxes.losos.cfd."},
                {"name": "abc.boxes.losos.cfd", "type": 1, "TTL": 300, "data": "203.0.113.7"}
            ]
        });
        assert_eq!(
            parse_doh(&body).unwrap(),
            vec![
                (5, "abc.boxes.losos.cfd.".to_string()),
                (1, "203.0.113.7".to_string())
            ]
        );
        assert_eq!(
            parse_doh(&serde_json::json!({"Status": 3})).unwrap(),
            vec![]
        );
        assert!(parse_doh(&serde_json::json!({"Status": 2})).is_err());
        assert!(parse_doh(&serde_json::json!({})).is_err());
    }

    #[test]
    fn txt_presentation_form_is_unquoted_and_joined() {
        assert_eq!(txt_text("\"losos-domain-v1=ab\""), "losos-domain-v1=ab");
        assert_eq!(txt_text("\"losos-\" \"domain\""), "losos-domain");
        assert_eq!(txt_text("plain"), "plain");
        assert_eq!(txt_text("\"a\\\"b\""), "a\"b");
        assert_eq!(txt_strings("\"losos-\" \"domain\""), ["losos-", "domain"]);
        assert_eq!(txt_strings("\"\""), [""]);
        assert_eq!(txt_strings("plain"), ["plain"]);
    }

    #[test]
    fn only_a_payable_seller_with_the_box_uuid_vouches() {
        use crate::market::Seller;
        let s = |uuid: Option<&str>| Seller {
            box_uuid: uuid.map(str::to_string),
            payout: Some("0x00000000000000000000000000000000000000aa".to_string()),
            payout_solana: None,
        };
        let v = Vouched::from_seller("t", Some(&s(Some(UUID)))).unwrap();
        assert_eq!((v.box_uuid.as_str(), v.tenant.as_str()), (UUID, "t"));
        assert!(Vouched::from_seller("t", Some(&s(None))).is_none());
        assert!(Vouched::from_seller("t", Some(&s(Some("not-a-uuid")))).is_none());
        assert!(Vouched::from_seller("t", None).is_none());
    }
}
