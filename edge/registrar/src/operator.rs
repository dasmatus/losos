//! The edge's half of `losos`, the terminal client (`docs/edge-terminal.md`).
//!
//! The envelope is the box's (`backend/access`, `docs/terminal-access.md`):
//! a request signed by a GPG key seeded in `losos.edgeGateway.access.gpgKeys` and
//! encrypted to this edge's own `OpenPGP` key, carrying a token made by
//! `provision token create`; the answer signed by the edge and encrypted back
//! to the signer. What differs is what a call can reach. A box forwards a
//! call to its own web API; an edge has none, so the paths here are the
//! whole surface: the overview, the list of sealed secrets, sealing one, a
//! reconcile, and the escrow's releaser key, which the edge makes itself so
//! it never exists anywhere else.
//!
//! Sealing runs `losos-seal-credential` with the value on its stdin. It runs through
//! `systemd-run` so it is outside this unit's sandbox (the registrar cannot
//! even see the sealed blobs) and outside its cgroup (the script
//! restarts units, and one of them may be this one).

mod seal;

use std::path::{Path, PathBuf};
use std::time::Duration;

use losos_access::{HostKey, Keyring, Opened, Replay, Tokens};
use miette::{miette, Result};
use serde::Deserialize;

/// The largest envelope `POST /operator/call` reads. A secret is at most
/// 64 KiB (the script's own limit); armour and encryption add a third.
pub const MAX_ENVELOPE_BYTES: usize = 256 * 1024;
/// The largest value `POST /secrets` passes on, the seal script's limit.
pub const MAX_SECRET_BYTES: usize = 64 * 1024;
/// How long the seal script may take: `systemd-creds` and one restart.
const SEAL_TIMEOUT: Duration = Duration::from_secs(20);
/// The unit the script must not restart in place: this one. It restarts it
/// a few seconds later instead, after the answer has gone out.
const SELF_UNIT: &str = "losos-registrar.service";

/// `serve --access-dir` and friends.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct OperatorOpts {
    /// The edge's own key (`host-key.asc`, made on the first start) and the
    /// token file (`tokens.json`).
    access_dir: String,
    /// The operator's seeded public keys, written by `modules/edge.nix` from
    /// `losos.edgeGateway.access.gpgKeys`. Missing is an empty ring.
    keys_file: String,
    /// `--seal-credential`: the `losos-seal-credential` script. `None` and
    /// the two secret paths answer 503.
    seal_script: Option<String>,
    /// `--systemd-run`: run the script as a transient unit. `None` runs it
    /// as a child, which only the tests do.
    systemd_run: Option<String>,
}

/// What `serve` holds for the terminal.
#[derive(losos_fields::Fields)]
#[fields(get(host, ring, tokens, replay))]
pub struct Operator {
    host: HostKey,
    ring: Keyring,
    tokens: Tokens,
    replay: Replay,
    seal: Option<Seal>,
}

struct Seal {
    script: PathBuf,
    systemd_run: Option<PathBuf>,
}

impl Operator {
    /// Open the key (making it on the first start), the ring and the token
    /// file. A seeded key that does not parse stops the edge: a typo in the
    /// seed is loud at start, not a key that silently never works.
    pub(crate) fn open(opts: &OperatorOpts, hostname: &str) -> Result<Operator> {
        let dir = Path::new(&opts.access_dir);
        let host =
            HostKey::load_or_create(&dir.join("host-key.asc"), &format!("LosOS edge {hostname}"))
                .map_err(|e| miette!("the edge's terminal key: {e}"))?;
        let ring = Keyring::load(Path::new(&opts.keys_file))
            .map_err(|e| miette!("{}: {e}", opts.keys_file))?;
        Ok(Operator {
            host,
            ring,
            tokens: Tokens::new(dir.join("tokens.json")),
            replay: Replay::default(),
            seal: opts.seal_script.as_ref().map(|s| Seal {
                script: PathBuf::from(s),
                systemd_run: opts.systemd_run.as_ref().map(PathBuf::from),
            }),
        })
    }

    pub fn can_seal(&self) -> bool {
        self.seal.is_some()
    }
}

/// The credential the edge makes itself (`modules/edge-credentials.nix`).
pub const RELEASER_SECRET: &str = "usdc-releaser-key";

/// One of the things a call can ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    Overview,
    ListSecrets,
    SetSecret {
        name: String,
        value: String,
    },
    Reconcile,
    /// The releaser's address, gas and escrows.
    Releaser,
    /// Make a releaser key here and seal it. `replace` makes a new one over
    /// a sealed key; without it a sealed key is a 409.
    NewReleaser {
        replace: bool,
    },
}

/// A call that opened but asks for something this edge does not answer.
/// Sealed like any answer: the signer is known by now.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct NotServed {
    status: u16,
    message: String,
}

fn not_served(status: u16, message: impl Into<String>) -> NotServed {
    NotServed {
        status,
        message: message.into(),
    }
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct NewReleaserBody {
    #[serde(default)]
    replace: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetBody {
    name: String,
    value: String,
}

/// A credential name as `losos.edgeGateway.credentials.secrets` keys them.
pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !name.starts_with('-')
}

/// Which [`Call`] the opened request is. The token's scope was already
/// checked against the method (`Tokens::authenticate`).
pub(crate) fn route(opened: &Opened) -> Result<Call, NotServed> {
    let r = opened.request();
    match (r.method().as_str(), r.path().as_str()) {
        ("GET", "/overview") => Ok(Call::Overview),
        ("GET", "/secrets") => Ok(Call::ListSecrets),
        ("POST", "/reconcile") => Ok(Call::Reconcile),
        ("GET", "/escrow/releaser") => Ok(Call::Releaser),
        ("POST", "/escrow/releaser") => {
            let body: NewReleaserBody = if r.body().is_null() {
                NewReleaserBody::default()
            } else {
                serde_json::from_value(r.body().clone())
                    .map_err(|e| not_served(400, format!("expected {{replace}}: {e}")))?
            };
            Ok(Call::NewReleaser {
                replace: body.replace,
            })
        }
        ("POST", "/secrets") => {
            let body: SetBody = serde_json::from_value(r.body().clone())
                .map_err(|e| not_served(400, format!("expected {{name, value}}: {e}")))?;
            if !valid_name(&body.name) {
                return Err(not_served(
                    400,
                    "a credential name is lowercase letters, digits and dashes",
                ));
            }
            if body.name == RELEASER_SECRET {
                return Err(not_served(
                    400,
                    "the edge makes the releaser key itself: POST /escrow/releaser",
                ));
            }
            if body.value.is_empty() || body.value.len() > MAX_SECRET_BYTES {
                return Err(not_served(400, "a secret is 1 byte to 64 KiB"));
            }
            if body.value.contains('\0') {
                return Err(not_served(400, "a secret cannot hold a NUL byte"));
            }
            Ok(Call::SetSecret {
                name: body.name,
                value: body.value,
            })
        }
        (_, "/overview" | "/secrets" | "/reconcile" | "/escrow/releaser") => {
            Err(not_served(405, "not with that method"))
        }
        (_, path) => Err(not_served(404, format!("an edge does not answer {path}"))),
    }
}

/// What the seal script said.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Sealed {
    ok: bool,
    /// stdout on success, stderr on failure, trimmed.
    output: String,
}

impl Operator {
    /// `[{name, sealed, updated}]`, from `losos-seal-credential --list`,
    /// which prints one `name<TAB>0|1<TAB>mtime` line per credential.
    pub(crate) async fn list_secrets(&self) -> Result<serde_json::Value, NotServed> {
        let out = self.run_seal(&["--list"], None).await?;
        if !out.ok {
            return Err(not_served(500, out.output));
        }
        Ok(serde_json::Value::Array(parse_list(&out.output)))
    }

    /// Whether `name` has a sealed blob, from the same list.
    pub(crate) async fn is_sealed(&self, name: &str) -> Result<bool, NotServed> {
        let rows = self.list_secrets().await?;
        Ok(rows
            .as_array()
            .into_iter()
            .flatten()
            .any(|row| row["name"] == name && row["sealed"] == true))
    }
}

/// The `--list` lines as the contract's rows. A line that does not parse is
/// left out rather than failing the list.
pub(crate) fn parse_list(text: &str) -> Vec<serde_json::Value> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let name = parts.next()?.trim();
            let sealed = parts.next()?.trim() == "1";
            let updated = parts.next().and_then(|m| m.trim().parse::<i64>().ok());
            valid_name(name).then(|| {
                serde_json::json!({
                    "name": name,
                    "sealed": sealed,
                    "updated": if sealed { updated } else { None },
                })
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
