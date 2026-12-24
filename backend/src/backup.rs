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
//! `crate::boxid`) and its next backup lands in the same repository.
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
//! the market ([`BoughtStorage`]). That volume's replicas sit on other
//! people's boxes, so it gets nothing restic did not already encrypt: the
//! edge runs restic's REST server on it and the box talks restic to it
//! through the edge (`edge/registrar/src/server/storage.rs`). The door is
//! opened by [`door_secret`], derived from the recovery code and the order,
//! of which the edge keeps only a hash ([`door_key`]). A new box that knows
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

pub use losos_backup::{BucketInput as TargetInput, Kind, Report, StorageClass};

/// The credential the bucket's keys are sealed under, in the lines
/// [`Target::env_file`] writes. `modules/credentials.nix` declares it.
pub const CREDENTIAL: &str = "backup-bucket";

/// The longest edge address bought storage accepts.
const MAX_URL: usize = 200;

/// Storage this box bought on the mesh, used in place of a bucket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoughtStorage {
    /// The storage order, `ord_<hex>`.
    pub order: String,
    /// The edge that sold it, `https://register.<domain>`, no trailing slash.
    pub edge: String,
}

/// Whether `id` is the shape of a market order id: `ord_` and lowercase hex.
#[must_use]
pub fn order_ok(id: &str) -> bool {
    id.strip_prefix("ord_").is_some_and(|hex| {
        !hex.is_empty()
            && hex.len() <= 48
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    crate::io_backend::hex(ring::digest::digest(&ring::digest::SHA256, bytes).as_ref())
}

/// The password of the backup door of `order`: SHA-256, in hex, of
/// `losos-backup-door`, the order id and the recovery code, a line each (no
/// newline after the code). `modules/backup.nix` makes the same one in the
/// shell from the code file a job is given, so the code typed for a restore
/// opens the door of the box that made the backup.
#[must_use]
pub fn door_secret(order: &str, code: &str) -> String {
    sha256_hex(format!("losos-backup-door\n{order}\n{}", code.trim()).as_bytes())
}

/// What the edge keeps of a door's password: its SHA-256 in hex.
#[must_use]
pub fn door_key(secret: &str) -> String {
    sha256_hex(secret.as_bytes())
}

/// Where backups go: a bucket (losos-project/common's [`Bucket`], checked
/// there), or storage bought on the mesh. Serialised whole only into the
/// 0600 file; the browser gets [`Target::public`].
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    /// The bucket; its fields are empty on bought storage.
    #[serde(flatten)]
    pub bucket: Bucket,
    /// Bought storage instead of a bucket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bought: Option<BoughtStorage>,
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

/// Something that cannot happen *now*: a job already running, an erase under
/// way. Answered as a 409 with the sentence.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Busy(pub &'static str);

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
    pub fn bought(order: &str, edge: &str) -> Result<Self, Invalid> {
        let order = order.trim();
        if !order_ok(order) {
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

/// Where a job is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    Running,
    Done,
    Failed,
    Cancelled,
}

/// The last or current backup or restore. Persisted in `state.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub kind: Kind,
    pub job: String,
    pub state: JobState,
    pub started_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<u64>,
    /// The last line of the script's log on a failure, for the owner.
    #[serde(default)]
    pub message: String,
    /// Polls in a row that could not read the unit (`crate::supervisor`'s
    /// grace, counted here so a restart of lososd does not reset it).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unknown_polls: u32,
}

fn is_zero<T: Default + PartialEq>(n: &T) -> bool {
    *n == T::default()
}

impl Job {
    #[must_use]
    pub fn running(&self) -> bool {
        self.state == JobState::Running
    }

    /// The transient unit a job runs as: `losos-backup-<job>` or
    /// `losos-restore-<job>`, one per job ([`Kind::unit`]).
    #[must_use]
    pub fn unit(kind: Kind, job: &str) -> String {
        kind.unit("losos", job)
    }
}

/// The recovery code the owner typed, normalised, or `None` when it is not
/// one. The restore unit reads it from a file as the repository password.
#[must_use]
pub fn normalise_code(code: &str) -> Option<String> {
    let code = code.trim().to_ascii_lowercase();
    crate::recovery::is_well_formed(&code).then_some(code)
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
mod tests {
    use super::*;

    fn input() -> TargetInput {
        TargetInput {
            endpoint: "https://s3.eu-central-1.amazonaws.com/".into(),
            bucket: "losos-backups".into(),
            prefix: "/kitchen-box/".into(),
            region: "eu-central-1".into(),
            access_key_id: "AKIAIOSFODNN7EXAMPLE".into(),
            secret_access_key: Some("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into()),
            storage_class: StorageClass::Standard,
        }
    }

    #[test]
    fn bought_storage_is_a_rest_repository_with_no_secret_in_the_file() {
        let t = Target::bought("ord_ab12", "https://register.example.org/").unwrap();
        assert_eq!(
            t.repository(),
            "rest:https://register.example.org/market/storage/ord_ab12/"
        );
        let env = t.env_file();
        assert_eq!(
            env,
            "RESTIC_REPOSITORY=rest:https://register.example.org/market/storage/ord_ab12/\nLOSOS_DOOR_ORDER=ord_ab12\n"
        );
        assert_eq!(Target::secret_from_env(&env), None);
        assert_eq!(t.public()["bought"]["order"], "ord_ab12");
        assert_eq!(t.public()["hasSecret"], false);
        // It survives the file it is kept in.
        let back: Target = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(back, t);
        for (order, edge) in [
            ("ord_AB", "https://register.example.org"),
            ("lst_ab", "https://register.example.org"),
            ("ord_ab", "http://register.example.org"),
            ("ord_ab", "https://register.example.org/x"),
            ("ord_ab", "https://user@register.example.org"),
        ] {
            assert!(Target::bought(order, edge).is_err(), "{order} {edge}");
        }
    }

    #[test]
    fn a_closed_door_is_named() {
        assert_eq!(
            explain_failure(
                Kind::Restore,
                1,
                "Fatal: unable to open repository: unexpected HTTP response (401): 401 Unauthorized"
            ),
            "the edge does not open this storage to this recovery code"
        );
    }

    #[test]
    fn the_door_secret_is_fixed_by_the_order_and_the_code() {
        let code = "0f8fad5b-d9cb-469f-a165-70867728950e";
        let secret = door_secret("ord_ab12", code);
        // `printf 'losos-backup-door\nord_ab12\n%s' CODE | sha256sum`, what
        // modules/backup.nix runs.
        assert_eq!(
            secret,
            "1cb11c44bb92be179a4d77ef9e9a12d4b891e46b9cad95ba2b2d7e35f28b95f2"
        );
        assert_eq!(secret, door_secret("ord_ab12", &format!("{code}\n")));
        assert_ne!(secret, door_secret("ord_ab13", code));
        assert_eq!(secret.len(), 64);
        assert_eq!(door_key(&secret), sha256_hex(secret.as_bytes()));
    }

    #[test]
    fn standard_sends_no_class_and_no_thaw() {
        let env = Target::from_input(input(), None).unwrap().env_file();
        assert!(!env.contains("LOSOS_S3_STORAGE_CLASS"), "{env}");
        assert!(!env.contains("LOSOS_S3_THAW"), "{env}");
    }

    #[test]
    fn a_glacier_class_reaches_restic_and_the_browser() {
        for (class, name, thaw) in [
            (StorageClass::GlacierInstant, "GLACIER_IR", false),
            (StorageClass::Glacier, "GLACIER", true),
            (StorageClass::DeepArchive, "DEEP_ARCHIVE", true),
        ] {
            let t = Target::from_input(
                TargetInput {
                    storage_class: class,
                    ..input()
                },
                None,
            )
            .unwrap();
            let env = t.env_file();
            assert!(
                env.contains(&format!("LOSOS_S3_STORAGE_CLASS={name}\n")),
                "{env}"
            );
            assert_eq!(env.contains("LOSOS_S3_THAW=1\n"), thaw, "{env}");
            assert_eq!(
                t.public()["storageClass"],
                serde_json::to_value(class).unwrap()
            );
        }
    }

    #[test]
    fn glacier_only_on_aws() {
        for ok in [
            "https://s3.amazonaws.com",
            "https://s3.eu-central-1.amazonaws.com",
            "https://s3.dualstack.us-east-1.amazonaws.com",
        ] {
            let t = TargetInput {
                endpoint: ok.into(),
                storage_class: StorageClass::DeepArchive,
                ..input()
            };
            assert!(Target::from_input(t, None).is_ok(), "{ok}");
        }
        for bad in [
            "https://minio.example.org:9000",
            "http://192.168.1.20:9000",
            "https://s3.amazonaws.com.attacker.example",
            "https://fakes3.example.org",
        ] {
            let t = TargetInput {
                endpoint: bad.into(),
                storage_class: StorageClass::Glacier,
                ..input()
            };
            assert!(Target::from_input(t, None).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_target_saved_before_the_choice_reads_as_standard() {
        let old = r#"{"endpoint":"https://s3.example.org","bucket":"b-1","accessKeyId":"AKID","secretAccessKey":"s"}"#;
        let t: Target = serde_json::from_str(old).unwrap();
        assert_eq!(t.bucket.storage_class, StorageClass::Standard);
        let input: TargetInput = serde_json::from_str(
            r#"{"endpoint":"https://s3.amazonaws.com","bucket":"b-1","accessKeyId":"AKID","storageClass":"deepArchive"}"#,
        )
        .unwrap();
        assert_eq!(input.storage_class, StorageClass::DeepArchive);
    }

    #[test]
    fn a_target_is_trimmed_and_named_for_restic() {
        let t = Target::from_input(input(), None).unwrap();
        assert_eq!(t.bucket.endpoint, "https://s3.eu-central-1.amazonaws.com");
        assert_eq!(t.bucket.prefix, "kitchen-box");
        assert_eq!(
            t.repository(),
            "s3:https://s3.eu-central-1.amazonaws.com/losos-backups/kitchen-box"
        );
        let env = t.env_file();
        assert!(env.contains("AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY\n"));
        assert!(env.contains("AWS_DEFAULT_REGION=eu-central-1\n"));
    }

    #[test]
    fn the_secret_never_reaches_the_browser_or_a_log() {
        let t = Target::from_input(input(), None).unwrap();
        let public = t.public().to_string();
        assert!(!public.contains("EXAMPLEKEY"));
        assert_eq!(t.public()["hasSecret"], true);
        assert!(!format!("{t:?}").contains("EXAMPLEKEY"));
    }

    #[test]
    fn leaving_the_secret_out_keeps_the_stored_one() {
        let stored = Target::from_input(input(), None).unwrap();
        let again = Target::from_input(
            TargetInput {
                secret_access_key: None,
                bucket: "other-bucket".into(),
                ..input()
            },
            Some(&stored),
        )
        .unwrap();
        assert_eq!(
            again.bucket.secret_access_key,
            stored.bucket.secret_access_key
        );
        assert_eq!(again.bucket.bucket, "other-bucket");
        // With nothing stored, it is required.
        assert!(Target::from_input(
            TargetInput {
                secret_access_key: None,
                ..input()
            },
            None
        )
        .is_err());
    }

    #[test]
    fn plain_http_only_inside_the_owners_network() {
        for ok in [
            "http://192.168.1.20:9000",
            "http://10.0.0.5",
            "http://nas.local:9000",
            "http://[fd00::1]:9000",
            "https://minio.example.org:9000",
        ] {
            let t = TargetInput {
                endpoint: ok.into(),
                ..input()
            };
            assert!(Target::from_input(t, None).is_ok(), "{ok}");
        }
        for bad in [
            "http://s3.amazonaws.com",
            "http://8.8.8.8",
            "ftp://nas.local",
            "https://user@host",
            "https://host/path",
            "https://",
            "s3.amazonaws.com",
        ] {
            let t = TargetInput {
                endpoint: bad.into(),
                ..input()
            };
            assert!(Target::from_input(t, None).is_err(), "{bad}");
        }
    }

    #[test]
    fn nothing_that_could_break_the_environment_file_gets_in() {
        for bad in ["a b", "a\"b", "a\\b", "a$b", "a\nb", ""] {
            let t = TargetInput {
                access_key_id: bad.into(),
                ..input()
            };
            assert!(Target::from_input(t, None).is_err(), "{bad:?}");
        }
        for bad in ["Upper", "ab", "a_b", "-ab"] {
            let t = TargetInput {
                bucket: bad.into(),
                ..input()
            };
            assert!(Target::from_input(t, None).is_err(), "{bad:?}");
        }
        for bad in ["../up", "a/./b", "a//b", "a b"] {
            let t = TargetInput {
                prefix: bad.into(),
                ..input()
            };
            assert!(Target::from_input(t, None).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn each_job_has_its_own_unit() {
        assert_eq!(Job::unit(Kind::Backup, "job-3"), "losos-backup-job-3");
        assert_eq!(Job::unit(Kind::Restore, "job-4"), "losos-restore-job-4");
    }

    #[test]
    fn a_report_needs_a_snapshot_id() {
        let r =
            Report::parse(r#"{"time":1700000000,"snapshot":"4f2a9c1e","files":12,"bytes":3400}"#)
                .unwrap();
        assert_eq!(r.snapshot, "4f2a9c1e");
        assert!(Report::parse(r#"{"time":1,"snapshot":""}"#).is_none());
        assert!(Report::parse(r#"{"time":1,"snapshot":"../x"}"#).is_none());
        assert!(Report::parse("not json").is_none());
    }

    #[test]
    fn a_typed_code_is_normalised() {
        assert_eq!(
            normalise_code(" 0F8FAD5B-D9CB-469F-A165-70867728950E \n").as_deref(),
            Some("0f8fad5b-d9cb-469f-a165-70867728950e")
        );
        assert!(normalise_code("not a code").is_none());
    }

    #[test]
    fn restics_refusals_are_said_plainly() {
        assert_eq!(
            explain_failure(Kind::Restore, 1, "Fatal: wrong password or no key found"),
            "the recovery code does not open this backup"
        );
        assert_eq!(
            explain_failure(Kind::Backup, 1, "Fatal: unable to open config file: Stat: The Access Key Id you provided does not exist in our records. (InvalidAccessKeyId)"),
            "the bucket refused the keys"
        );
        assert_eq!(
            explain_failure(Kind::Backup, 2, ""),
            "backup failed (exit 2)"
        );
    }
}
