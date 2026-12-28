//! Backups to an S3 bucket the owner names, and pulling them back.
//!
//! # What goes where
//!
//! The copy is made by `restic`, run by the `losos-backup` and
//! `losos-restore` scripts in `modules/backup.nix` as `systemd-run`
//! transient units, the same way a rebuild runs (`crate::supervisor`). lososd
//! never reads the owner's files: it is sandboxed away from both data
//! domains (`ProtectHome=true`), and a transient unit is started by PID 1
//! outside that sandbox. What lososd owns is the decision: which bucket,
//! whether a job may start, and what its outcome means.
//!
//! # Encrypted on the box, opened by the recovery code
//!
//! restic encrypts every chunk before it leaves the box (AES-256 in counter
//! mode with Poly1305), so the bucket only ever holds ciphertext and the
//! bucket's operator learns sizes and times, nothing else. The repository
//! password is the box's recovery code (`crate::recovery`), the UUID the
//! first-run wizard told the owner to write down. Two reasons, both about the
//! day the backup is needed:
//!
//!   * the box that made the backup may be gone, so the key cannot live only
//!     on it, and the recovery code is the one secret the owner already keeps
//!     somewhere else;
//!   * a second passphrase is a second thing to lose, and a backup whose key
//!     is lost is no backup.
//!
//! A restore brings the old code back with the data, so the restored box
//! keeps the identity it had (its box UUID is derived from the code,
//! `crate::box_id`) and its next backup lands in the same repository.
//!
//! # The fscrypt domain
//!
//! `/home/shared/data` is an fscrypt policy (`modules/fscrypt.nix`). Linux
//! hands out no ciphertext for a locked fscrypt file: `open()` fails with
//! `ENOKEY`. So the backup script unlocks the policy for the length of the
//! copy when sharing has left it locked, locks it again afterwards, and
//! restic encrypts what it read before upload. On restore the files are
//! written into the new box's own policy, under its own key. At no point is
//! the domain stored anywhere in plain text.
//!
//! # Glacier
//!
//! On AWS the owner can pick a storage class ([`StorageClass`]). restic
//! stores only the data packs in it; its own metadata (the config, keys,
//! index, snapshots and tree packs) stays in S3 Standard whatever the class,
//! so listing, checking a code and tidying old backups stay instant. Glacier
//! Instant Retrieval reads back like Standard. Glacier Flexible Retrieval and
//! Deep Archive objects must be thawed before they can be read, so a restore
//! from them asks AWS to thaw each pack and waits (restic's `s3-restore`
//! feature): hours, not minutes, and AWS charges for the retrieval. Pruning
//! there deletes only packs nothing uses any more and never repacks, which
//! would need a thaw too.
//!
//! # Storage bought on the mesh
//!
//! Instead of a bucket, a box can keep its backups on storage it bought on
//! the market ([`BoughtStorage`]). That volume is on another
//! person's box, so it gets nothing restic did not already encrypt: the
//! seller's box runs restic's REST server on it and the box talks to that
//! through the edge (`edge/registrar/src/server/storage`). The door is
//! opened by [`Door::secret`], derived from the recovery code and the order,
//! of which the edge keeps only a hash ([`Door::key`]). A new box that knows
//! the recovery code can therefore restore from it, as from a bucket, with
//! nothing else from the old box.
//!
//! # Secrets
//!
//! The bucket's keys are the credential [`CREDENTIAL`] in the box's
//! credential store (`crate::credentials`), encrypted to the TPM or the host
//! key, and systemd opens it into each job's own credential directory
//! (`LoadCredentialEncrypted=`). The JSON that says which bucket keeps no
//! secret. The key is never an argument vector, never in `overrides.nix`
//! (which is committed to LosOS Repos), and never sent back to the browser,
//! which sees only whether one is set.

use losos_backup::{Bucket, Failure, Variable};
use serde::{Deserialize, Serialize};
use std::fmt;

pub use losos_backup::{BucketInput as TargetInput, Report, StorageClass};
pub use losos_state_core::backup::{Busy, Door, Job, JobState, Kind};

/// The credential the bucket's keys are sealed under, in the lines
/// [`Target::env_file`] writes. `modules/credentials.nix` declares it.
pub const CREDENTIAL: &str = "backup-bucket";

/// The longest edge address bought storage accepts.
const MAX_URL: usize = 200;

/// Storage this box bought on the mesh, used in place of a bucket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(order))]
#[serde(rename_all = "camelCase")]
pub struct BoughtStorage {
    /// The storage order, `ord_<hex>`.
    order: String,
    /// The edge that sold it, `https://register.<domain>`, no trailing slash.
    edge: String,
}

/// Where backups go: a bucket (losos-project/common's [`Bucket`], checked
/// there), or storage bought on the mesh. Serialised whole only into the
/// 0600 file; the browser gets [`Target::public`].
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit(bucket))]
#[serde(rename_all = "camelCase")]
pub struct Target {
    /// The bucket; its fields are empty on bought storage.
    #[serde(flatten)]
    bucket: Bucket,
    /// Bought storage instead of a bucket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bought: Option<BoughtStorage>,
}

impl fmt::Debug for Target {
    /// [`Bucket`]'s own `Debug` already leaves the secret out.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Target")
            .field("bucket", &self.bucket)
            .field("bought", &self.bought)
            .finish()
    }
}

/// A target the owner can fix: the sentence names the field. Answered as a
/// 400 with the sentence.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Invalid {
    /// A bucket field, in common's words.
    #[error("{0}")]
    Bucket(losos_backup::Invalid),
    /// Anything else about a backup that the owner can fix.
    #[error("{0}")]
    Said(&'static str),
}

impl Target {
    /// Check every field and merge in the stored secret when none was sent.
    ///
    /// # Errors
    /// [`Invalid`] naming the first field that is wrong.
    pub fn from_input(input: TargetInput, stored: Option<&Target>) -> Result<Target, Invalid> {
        let bucket = input
            .into_bucket(stored.map(|t| &t.bucket))
            .map_err(Invalid::Bucket)?;
        Ok(Target {
            bucket,
            bought: None,
        })
    }

    /// Back up to bought storage: `order` at the edge `edge`.
    ///
    /// # Errors
    /// [`Invalid`] for an order id or an edge address of the wrong shape.
    pub fn on_mesh(order: &str, edge: &str) -> Result<Self, Invalid> {
        let order = order.trim();
        if !Door::is_order(order) {
            return Err(Invalid::Said("that is not a storage order of this box"));
        }
        let edge = edge.trim().trim_end_matches('/');
        let host = edge.strip_prefix("https://").unwrap_or_default();
        if host.is_empty()
            || host.len() > MAX_URL
            || !host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'))
        {
            return Err(Invalid::Said(
                "the edge's address is not an https:// address",
            ));
        }
        Ok(Target {
            bucket: Bucket {
                endpoint: String::new(),
                bucket: String::new(),
                prefix: String::new(),
                region: String::new(),
                access_key_id: String::new(),
                secret_access_key: String::new(),
                storage_class: StorageClass::Standard,
            },
            bought: Some(BoughtStorage {
                order: order.to_string(),
                edge: edge.to_string(),
            }),
        })
    }

    /// restic's name for the repository: `s3:<endpoint>/<bucket>[/<prefix>]`,
    /// or `rest:<edge>/market/storage/<order>/` on bought storage.
    #[must_use]
    pub fn repository(&self) -> String {
        match &self.bought {
            Some(b) => format!("rest:{}/market/storage/{}/", b.edge, b.order),
            None => self.bucket.repository(),
        }
    }

    /// The `EnvironmentFile=` the units read: the bucket's lines, or on
    /// bought storage the repository and the order, with no secret at all
    /// (the scripts make the door's password from the code file a job is
    /// given).
    #[must_use]
    pub fn env_file(&self) -> String {
        match &self.bought {
            Some(b) => format!(
                "{}={}\nLOSOS_DOOR_ORDER={}\n",
                Variable::Repository.name(),
                self.repository(),
                b.order
            ),
            None => self.bucket.env_file(),
        }
    }

    /// What the browser may see: everything but the secret, whether one is
    /// set, and the bought storage.
    #[must_use]
    pub fn public(&self) -> serde_json::Value {
        let mut public = self.bucket.public();
        public["bought"] = serde_json::json!(self.bought);
        public
    }

    /// The secret key out of [`Target::env_file`]'s lines.
    #[must_use]
    pub fn secret_from_env(text: &str) -> Option<String> {
        Variable::SecretAccessKey.read(text)
    }
}

/// Turn a script's last log line into the sentence the owner sees: restic's
/// common refusals in common's words ([`Failure`]), the password one about
/// the recovery code, and bought storage's closed door; anything else is
/// passed on.
#[must_use]
pub fn explain_failure(kind: Kind, code: i32, tail: &str) -> String {
    let lower = tail.to_ascii_lowercase();
    // The backup door on bought storage answers 401 to a recovery code that
    // is not the buyer's, or before the door has a key.
    let door = lower.contains("(401)") || lower.contains("401 unauthorized");
    match Failure::classify(code, tail) {
        Failure::WrongPassword => "the recovery code does not open this backup".to_string(),
        f @ (Failure::KeysRefused | Failure::Unreachable) => f.to_string(),
        _ if door => "the edge does not open this storage to this recovery code".to_string(),
        Failure::Other(..) if tail.is_empty() => format!("{} failed (exit {code})", kind.as_str()),
        Failure::Other(..) => format!("{} failed (exit {code}): {tail}", kind.as_str()),
        f => f.to_string(),
    }
}

#[cfg(test)]
mod tests;
