//! `OpenPGP` in LosOS Mail: the public half, on the box.
//!
//! **Where the private key lives.** A person's key is made, or imported, in
//! their browser (OpenPGP.js, `admin-ui/app/src/mail/pgp.ts`), and it is
//! locked there with a passphrase before anything is sent here. What the box
//! keeps is that locked key, sealed again with `systemd-creds` to the TPM or
//! to the host key (`crate::credentials`), so a copy of the disk does not
//! carry it either, and the public key. Nothing on the box ever holds the
//! passphrase: decrypting and signing happen in the browser, after the
//! person types it. [`check_own`] refuses a private key that is not locked.
//!
//! **What the box does with keys.** Everything that needs only public keys:
//!
//!   * it checks a person's public key before it takes it (self-signatures,
//!     an encryption subkey, a user ID with their own address);
//!   * it publishes that key in the box's Web Key Directory, files under
//!     `/var/lib/losos-wkd` that nginx serves at
//!     `/.well-known/openpgpkey/` (`modules/mail.nix`);
//!   * it puts an `Autocrypt:` header on every message the person sends
//!     ([`Autocrypt::header`]) and learns the key in the header of every
//!     message the person opens ([`Autocrypt::parse`]);
//!   * it finds someone else's key for the composer and for checking a
//!     signature ([`Keys::find`]): a person on this box, a card in LosOS
//!     Contacts with a `KEY`, a key learned from Autocrypt, the recipient's
//!     own Web Key Directory, then a keyserver (keys.openpgp.org unless
//!     `losos.mail.keyserver` says otherwise).
//!
//! The browser checks every key it is handed again before it encrypts to
//! it; this module is where keys are found and kept, not the last word on
//! them. What needs no rPGP, file or program is `losos_mail_core::keys`'s.

use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use pgp::composed::{ArmorOptions, Deserializable, SignedPublicKey, SignedSecretKey};
use pgp::ser::Serialize as _;
use pgp::types::KeyDetails;

pub use losos_mail_core::keys::*;
use losos_mail_core::{Address, Limit, Refused};

/// A person's own key, sealed to what this box seals to.
pub type Mine = losos_mail_core::keys::Mine<crate::credentials::Key>;

fn refuse<T>(status: u16, message: impl Into<String>) -> Result<T, Refused> {
    Err(Refused::new(status, message.into()))
}

fn broken(what: &str, e: impl std::fmt::Display) -> Refused {
    tracing::warn!(what, error = %e, "the mail key store failed");
    Refused::new(500, format!("the box could not {what}"))
}

// ── Reading keys ───────────────────────────────────────────────────────────

/// A public key the box has checked.
#[derive(Debug, Clone)]
pub struct PublicKey {
    facts: KeyFacts,
    key: SignedPublicKey,
}

impl PublicKey {
    /// The key, armoured, for the browser.
    pub fn armored(&self) -> String {
        self.key
            .to_armored_string(ArmorOptions::default())
            .unwrap_or_default()
    }

    /// The key as binary packets, for WKD and Autocrypt. Serialised from
    /// the parsed public key, so nothing secret can ride along.
    pub fn binary(&self) -> Vec<u8> {
        self.key.to_bytes().unwrap_or_default()
    }

    /// Add every usable key in `bytes` to what was found.
    fn offer(bytes: &[u8], source: Source, found: &mut Matches) {
        for key in read_public(bytes) {
            found.add(source, &key.facts, || key.armored());
        }
    }
}

fn has_encryption_key(key: &SignedPublicKey) -> bool {
    let primary = key.details.users.iter().any(|u| {
        u.signatures.iter().any(|s| {
            let f = s.key_flags();
            f.encrypt_comms() || f.encrypt_storage()
        })
    }) && key.primary_key.algorithm().can_encrypt();
    primary
        || key.public_subkeys.iter().any(|sub| {
            sub.key.algorithm().can_encrypt()
                && sub.signatures.iter().any(|s| {
                    let f = s.key_flags();
                    f.encrypt_comms() || f.encrypt_storage()
                })
        })
}

fn checked(key: SignedPublicKey) -> Option<PublicKey> {
    if key.verify_bindings().is_err() || !has_encryption_key(&key) {
        return None;
    }
    let user_ids = key
        .details
        .users
        .iter()
        .map(|u| String::from_utf8_lossy(u.id.id()).into_owned())
        .collect();
    Some(PublicKey {
        facts: KeyFacts::build()
            .fingerprint(format!("{:X}", key.fingerprint()))
            .user_ids(user_ids)
            .created(i64::from(key.created_at().as_secs()))
            .done(),
        key,
    })
}

/// Every usable public key in `bytes`, armoured or binary, one or several.
/// A key whose self-signatures do not hold, or that nothing could be
/// encrypted to, is left out.
pub fn read_public(bytes: &[u8]) -> Vec<PublicKey> {
    if bytes.is_empty() || bytes.len() > Limit::Key.value() {
        return Vec::new();
    }
    let Ok((keys, _)) = SignedPublicKey::from_reader_many(bytes) else {
        return Vec::new();
    };
    keys.filter_map(Result::ok).filter_map(checked).collect()
}

/// What a person sent to set their key: the public half, and the private
/// half locked with their passphrase.
#[derive(Debug, Clone)]
pub struct Own {
    public: PublicKey,
    /// The locked key as the browser armoured it, kept byte for byte.
    locked: String,
}

/// Check a person's key before the box keeps it: the public key is whole
/// and has their `address`, and the private key is the same key, every
/// part of it locked with a passphrase.
pub(crate) fn check_own(public: &str, locked: &str, address: &str) -> Result<Own, Refused> {
    if public.len() > Limit::Key.value() || locked.len() > Limit::Key.value() {
        return refuse(413, "that key is larger than a mail key needs to be");
    }
    let mut keys = read_public(public.as_bytes());
    if keys.len() != 1 {
        return refuse(
            400,
            "that is not one public key that mail can be encrypted to",
        );
    }
    let public = keys.remove(0);
    if !public.facts.names(address) {
        return refuse(
            400,
            format!(
                "the key is for {}, not for {address}",
                public.facts.emails().join(", ")
            ),
        );
    }
    let Ok((secret, _)) = SignedSecretKey::from_string(locked) else {
        return refuse(400, "that is not a private key");
    };
    if format!("{:X}", secret.fingerprint()) != *public.facts.fingerprint() {
        return refuse(
            400,
            "the private key and the public key are not the same key",
        );
    }
    let unlocked = !secret.primary_key.secret_params().is_encrypted()
        || secret
            .secret_subkeys
            .iter()
            .any(|s| !s.key.secret_params().is_encrypted());
    if unlocked {
        return refuse(
            400,
            "lock the private key with a passphrase before the box keeps it",
        );
    }
    Ok(Own {
        public,
        locked: locked.to_string(),
    })
}

// ── The store ──────────────────────────────────────────────────────────────

/// `curl`, which is on lososd's path (`modules/daemon.nix`): https only,
/// redirects included, a short timeout, a size cap.
pub struct Curl;

impl Fetch for Curl {
    fn get(&self, url: &str) -> Option<Vec<u8>> {
        let out = Command::new("curl")
            .args([
                "--silent",
                "--fail",
                "--location",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--max-redirs",
                "3",
                "--connect-timeout",
                "4",
                "--max-time",
                "8",
                "--max-filesize",
                &Limit::Key.value().to_string(),
                "--",
                url,
            ])
            .output()
            .ok()?;
        (out.status.success() && out.stdout.len() <= Limit::Key.value()).then_some(out.stdout)
    }
}

/// People's keys: theirs, the ones they learned, and the box's WKD.
pub struct Keys {
    /// `/var/lib/losos/mail-keys`, one directory per person.
    dir: PathBuf,
    /// `/var/lib/losos-wkd`, which nginx serves.
    wkd: PathBuf,
    domain: String,
    keyserver: Option<Keyserver>,
    seal: Box<dyn crate::credentials::Seal>,
    fetch: Box<dyn Fetch>,
}

fn write_file(path: &Path, bytes: &[u8], mode: u32) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(mode)
            .open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(mode))?;
    std::fs::rename(&tmp, path)
}

impl Keys {
    pub(crate) fn new(
        dir: PathBuf,
        wkd: PathBuf,
        domain: String,
        keyserver: Option<&str>,
        seal: Box<dyn crate::credentials::Seal>,
        fetch: Box<dyn Fetch>,
    ) -> Keys {
        Keys {
            dir,
            wkd,
            domain,
            keyserver: keyserver.and_then(Keyserver::at),
            seal,
            fetch,
        }
    }

    /// From `$LOSOS_MAIL_KEYS_DIR`, `$LOSOS_MAIL_WKD_DIR` and
    /// `$LOSOS_MAIL_KEYSERVER`, which `modules/mail.nix` sets.
    pub fn from_env(domain: &str) -> Keys {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        Keys::new(
            var("LOSOS_MAIL_KEYS_DIR")
                .map_or_else(|| "/var/lib/losos/mail-keys".into(), PathBuf::from),
            var("LOSOS_MAIL_WKD_DIR").map_or_else(|| "/var/lib/losos-wkd".into(), PathBuf::from),
            domain.to_string(),
            var("LOSOS_MAIL_KEYSERVER")
                .as_deref()
                .map(|k| k.trim_end_matches('/')),
            Box::new(crate::credentials::SystemdCreds),
            Box::new(Curl),
        )
    }

    fn home(&self, person: &str) -> Result<PathBuf, Refused> {
        Ok(self.dir.join(Person::named(person)?.as_str()))
    }

    /// `person`'s public key, if they set one.
    pub(crate) fn public(&self, person: &str) -> Option<PublicKey> {
        let bytes = std::fs::read(self.home(person).ok()?.join("public.pgp")).ok()?;
        read_public(&bytes).into_iter().next()
    }

    /// Everything about `person`'s own key, or `None` before they set one.
    pub(crate) fn mine(&self, person: &str) -> Result<Option<Mine>, Refused> {
        let Some(public) = self.public(person) else {
            return Ok(None);
        };
        let home = self.home(person)?;
        let (locked, sealed) = match std::fs::read_to_string(home.join("sealed-to")) {
            Ok(to) => {
                let key = match to.trim() {
                    "tpm2" => crate::credentials::Key::Tpm2,
                    _ => crate::credentials::Key::Host,
                };
                let bytes = self
                    .seal
                    .open(
                        &Person::named(person)?.credential(),
                        &home.join("locked.cred"),
                    )
                    .map_err(|e| broken("open the sealed private key", e))?;
                (String::from_utf8_lossy(&bytes).into_owned(), Some(key))
            }
            Err(_) => (
                std::fs::read_to_string(home.join("locked.asc"))
                    .map_err(|e| broken("read the private key", e))?,
                None,
            ),
        };
        Ok(Some(
            Mine::build()
                .public_key(public.armored())
                .fingerprint(public.facts.fingerprint().clone())
                .user_ids(public.facts.user_ids().clone())
                .created(public.facts.created())
                .locked_key(locked)
                .sealed(sealed)
                .wkd(Wkd::url(&self.domain, person))
                .done(),
        ))
    }

    /// Keep `person`'s key: the locked private key sealed with `sealed_to`
    /// (or, on a box with no credential store, as it came, already locked),
    /// the public key beside it and in the WKD.
    pub(crate) fn set(
        &self,
        person: &str,
        own: &Own,
        sealed_to: Option<crate::credentials::Key>,
    ) -> Result<(), Refused> {
        let home = self.home(person)?;
        std::fs::create_dir_all(&home).map_err(|e| broken("make the key folder", e))?;
        let _ = std::fs::set_permissions(&self.dir, std::fs::Permissions::from_mode(0o700));
        if let Some(key) = sealed_to {
            self.seal
                .seal(
                    &Person::named(person)?.credential(),
                    key,
                    own.locked.as_bytes(),
                    &home.join("locked.cred"),
                )
                .map_err(|e| broken("seal the private key", e))?;
            // systemd-creds leaves its file to the umask.
            std::fs::set_permissions(
                home.join("locked.cred"),
                std::fs::Permissions::from_mode(0o600),
            )
            .map_err(|e| broken("keep the private key", e))?;
            write_file(&home.join("sealed-to"), key.as_arg().as_bytes(), 0o600)
                .map_err(|e| broken("keep the private key", e))?;
            let _ = std::fs::remove_file(home.join("locked.asc"));
        } else {
            write_file(&home.join("locked.asc"), own.locked.as_bytes(), 0o600)
                .map_err(|e| broken("keep the private key", e))?;
            let _ = std::fs::remove_file(home.join("locked.cred"));
            let _ = std::fs::remove_file(home.join("sealed-to"));
        }
        let binary = own.public.binary();
        write_file(&home.join("public.pgp"), &binary, 0o600)
            .map_err(|e| broken("keep the public key", e))?;
        self.publish(person, Some(&binary))
    }

    /// Forget `person`'s key, and take it out of the WKD.
    /// # Errors
    /// When the key store cannot be written.
    pub fn remove(&self, person: &str) -> Result<(), Refused> {
        let home = self.home(person)?;
        for f in ["public.pgp", "locked.cred", "locked.asc", "sealed-to"] {
            match std::fs::remove_file(home.join(f)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(broken("remove the key", e)),
            }
        }
        self.publish(person, None)
    }

    /// Put `key` in the WKD under `person`, or take it out: the direct
    /// method's `hu/<hash>` and the advanced method's
    /// `<domain>/hu/<hash>`, each with the `policy` file the spec asks for.
    fn publish(&self, person: &str, key: Option<&[u8]>) -> Result<(), Refused> {
        let hash = Wkd::hash(person);
        let roots = [self.wkd.clone(), self.wkd.join(&self.domain)];
        for root in &roots {
            let file = root.join("hu").join(&hash);
            match key {
                Some(bytes) => {
                    write_file(&file, bytes, 0o644).map_err(|e| broken("publish the key", e))?;
                    for dir in [root.clone(), root.join("hu")] {
                        let _ =
                            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755));
                    }
                    let policy = root.join("policy");
                    if !policy.exists() {
                        write_file(&policy, b"", 0o644)
                            .map_err(|e| broken("publish the key", e))?;
                    }
                }
                None => match std::fs::remove_file(&file) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(broken("unpublish the key", e)),
                },
            }
        }
        let _ = std::fs::set_permissions(&self.wkd, std::fs::Permissions::from_mode(0o755));
        Ok(())
    }

    /// Put back in the WKD every key a person kept, after the directory
    /// was lost (it is not where the keys are kept, only where they are
    /// shown). Called once at start.
    pub fn republish(&self) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return;
        };
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            if let Ok(bytes) = std::fs::read(entry.path().join("public.pgp")) {
                if let Err(e) = self.publish(&name, Some(&bytes)) {
                    tracing::warn!(person = %name, error = %e, "could not publish a mail key");
                }
            }
        }
    }

    fn peers(&self, person: &str) -> Peers {
        self.home(person)
            .ok()
            .and_then(|h| std::fs::read(h.join("peers.json")).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// Learn the key in an `Autocrypt:` header of a message `person` opened,
    /// sent by `from` at `sent` (RFC 3339): kept when it is the sender's own
    /// address and the message is newer than the one the key on file came
    /// from. Mail from the person themselves teaches nothing.
    pub fn learn(&self, person: &str, own_address: &str, from: &str, sent: &str, header: &str) {
        let Some(taught) = Autocrypt::taught(header, from, own_address) else {
            return;
        };
        let Some(key) = read_public(taught.key()).into_iter().next() else {
            return;
        };
        let mut peers = self.peers(person);
        if !peers.takes(taught.addr(), sent) {
            return;
        }
        let peer = Peer::build()
            .key(key.armored())
            .fingerprint(key.facts.fingerprint().clone())
            .seen(sent.to_string())
            .done();
        peers.put(taught.addr(), peer);
        let Ok(home) = self.home(person) else { return };
        let bytes = serde_json::to_vec(&peers).unwrap_or_default();
        if let Err(e) = write_file(&home.join("peers.json"), &bytes, 0o600) {
            tracing::warn!(error = %e, "could not keep a key learned from Autocrypt");
        }
    }

    /// The keys `person` may encrypt to `email` with, or check it against,
    /// best first: on the box's own domain the box alone; else `contacts`
    /// (LosOS Contacts' cards) and Autocrypt, then WKD and the keyserver.
    /// # Errors
    /// When the key store cannot be read.
    pub fn find(
        &self,
        person: &str,
        email: &str,
        contacts: impl FnOnce() -> Vec<String>,
    ) -> Result<Vec<Found>, Refused> {
        let email = email.trim().to_ascii_lowercase();
        if !Address::valid(&email) {
            return refuse(400, format!("{email} is not an email address"));
        }
        let (local, domain) = email.rsplit_once('@').unwrap_or_default();
        let mut found = Matches::of(&email);
        if domain == self.domain {
            return Ok(self
                .public(local)
                .map(|key| Found::new(Source::Box, &key.facts, key.armored()))
                .into_iter()
                .collect());
        }
        for card in contacts() {
            for key in Vcard::read(&card).keys(&email) {
                PublicKey::offer(&key, Source::Contacts, &mut found);
            }
        }
        if let Some(peer) = self.peers(person).get(&email) {
            if let Some(key) = read_public(peer.key().as_bytes()).first() {
                found.add(Source::Autocrypt, &key.facts, || key.armored());
            }
        }
        if !found.is_empty() {
            return Ok(found.into_found());
        }
        for url in Wkd::urls(&email).into_iter().flatten() {
            if let Some(bytes) = self.fetch.get(&url) {
                PublicKey::offer(&bytes, Source::Wkd, &mut found);
                if !found.is_empty() {
                    return Ok(found.into_found());
                }
            }
        }
        let asked = self.keyserver.as_ref().and_then(|k| k.by_email(&email));
        if let Some(bytes) = asked.and_then(|url| self.fetch.get(&url)) {
            PublicKey::offer(&bytes, Source::Keyserver, &mut found);
        }
        Ok(found.into_found())
    }
}

#[cfg(test)]
mod tests;
