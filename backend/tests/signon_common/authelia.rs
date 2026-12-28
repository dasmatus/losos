//! A database shaped as Authelia 4.39 leaves it, for the import tests: the
//! tables as its SQLite migrations end up, and values sealed as its Go
//! code seals them (AES-256-GCM, nonce first, under a key from HKDF-SHA256
//! or, before schema 25, the SHA-256 of the configured key).

use base64::Engine;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use rusqlite::{params, Connection};
use std::path::Path;

/// The tables of Authelia's last migrations that the import reads.
fn tables() -> &'static str {
    "CREATE TABLE migrations (
       id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
       applied TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
       version_before INTEGER NULL DEFAULT NULL, version_after INTEGER NOT NULL,
       application_version VARCHAR(128) NOT NULL);
     CREATE TABLE encryption (
       id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, name VARCHAR(100), value BLOB NOT NULL);
     CREATE UNIQUE INDEX encryption_name_key ON encryption (name);
     CREATE TABLE totp_configurations (
       id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
       created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
       last_used_at DATETIME NULL DEFAULT NULL, username VARCHAR(100) NOT NULL,
       issuer VARCHAR(100), algorithm VARCHAR(6) NOT NULL DEFAULT 'SHA1',
       digits INTEGER NOT NULL DEFAULT 6, period INTEGER NOT NULL DEFAULT 30,
       secret BLOB NOT NULL);
     CREATE UNIQUE INDEX totp_configurations_username_key ON totp_configurations (username);
     CREATE TABLE webauthn_credentials (
       id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
       created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
       last_used_at DATETIME NULL DEFAULT NULL, rpid VARCHAR(512) NOT NULL,
       username VARCHAR(100) NOT NULL, description VARCHAR(64) NOT NULL,
       kid VARCHAR(512) NOT NULL, aaguid CHAR(36) NULL, attestation_type VARCHAR(32),
       attachment VARCHAR(64), transport VARCHAR(64) DEFAULT '', sign_count INTEGER DEFAULT 0,
       clone_warning BOOLEAN NOT NULL DEFAULT FALSE, legacy BOOLEAN NOT NULL DEFAULT FALSE,
       discoverable BOOLEAN NOT NULL, present BOOLEAN NOT NULL DEFAULT FALSE,
       verified BOOLEAN NOT NULL DEFAULT FALSE, backup_eligible BOOLEAN NOT NULL DEFAULT FALSE,
       backup_state BOOLEAN NOT NULL DEFAULT FALSE, public_key BLOB NOT NULL);
     CREATE UNIQUE INDEX webauthn_credentials_kid_key ON webauthn_credentials (kid);
     CREATE UNIQUE INDEX webauthn_credentials_lookup_key
       ON webauthn_credentials (rpid, username, description);
     CREATE TABLE webauthn_users (
       id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, rpid VARCHAR(512) NOT NULL,
       username VARCHAR(100) NOT NULL, userid CHAR(64) NOT NULL);
     CREATE UNIQUE INDEX webauthn_users_lookup_key ON webauthn_users (rpid, username);
     ALTER TABLE webauthn_credentials ADD COLUMN attestation BLOB NULL DEFAULT NULL;
     ALTER TABLE webauthn_credentials RENAME COLUMN attestation_type TO attestation_format;
     ALTER TABLE webauthn_credentials ADD COLUMN attestation_type VARCHAR(32) NOT NULL DEFAULT '';"
}

/// One passkey row to write.
#[derive(losos_fields::Fields)]
#[fields(get(label, legacy), set(label, legacy), build)]
pub(crate) struct AutheliaPasskey<'a> {
    rp_id: &'a str,
    name: &'a str,
    label: &'a str,
    id: &'a [u8],
    cose: &'a [u8],
    sign_count: u32,
    handle: Option<&'a str>,
    legacy: bool,
}

/// Authelia's database at a path, with its key.
pub(crate) struct AutheliaDb {
    conn: Connection,
    key: LessSafeKey,
    version: i64,
}

impl AutheliaDb {
    /// A new database at `path` at schema `version`, keyed by `material`.
    pub(crate) fn make(path: &Path, version: i64, material: &str) -> AutheliaDb {
        let conn = Connection::open(path).expect("db");
        conn.execute_batch(tables()).expect("tables");
        conn.execute(
            "INSERT INTO migrations (version_before, version_after, application_version)
             VALUES (?1, ?2, 'v4.39.28')",
            params![version - 1, version],
        )
        .expect("migration");
        let mut bytes = [0_u8; 32];
        if version < 25 {
            bytes.copy_from_slice(
                ring::digest::digest(&ring::digest::SHA256, material.as_bytes()).as_ref(),
            );
        } else {
            let info = [&b"authelia:kdf:storage:encryption_key:v1"[..]];
            ring::hkdf::Salt::new(ring::hkdf::HKDF_SHA256, &[])
                .extract(material.as_bytes())
                .expand(&info, ring::hkdf::HKDF_SHA256)
                .expect("expand")
                .fill(&mut bytes)
                .expect("fill");
        }
        let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &bytes).expect("key"));
        let db = AutheliaDb { conn, key, version };
        let check = db.seal(b"0c3f5ab2-check", "encryption", "value", "check", None);
        db.conn
            .execute(
                "INSERT INTO encryption (name, value) VALUES ('check', ?1)",
                params![check],
            )
            .expect("check");
        db
    }

    /// `plain` sealed as `utils.Encrypt` seals it for the given place.
    pub(crate) fn seal(
        &self,
        plain: &[u8],
        table: &str,
        column: &str,
        row: &str,
        issuer: Option<&str>,
    ) -> Vec<u8> {
        let aad = match (self.version, issuer) {
            (..25, _) => String::new(),
            (25, None) => format!("authelia:storage:{table}:{column}"),
            (25, Some(by)) => format!("authelia:storage:{table}:{by}:{column}"),
            (_, None) => format!("authelia:storage:{table}:{column}:{row}"),
            (_, Some(by)) => format!("authelia:storage:{table}:{column}:{row}:{by}"),
        };
        let mut nonce = [0_u8; 12];
        ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut nonce)
            .expect("nonce");
        let mut body = plain.to_vec();
        self.key
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(aad.as_bytes()),
                &mut body,
            )
            .expect("seal");
        let mut out = nonce.to_vec();
        out.extend(body);
        out
    }

    /// An authenticator app with the base32 `secret`.
    pub(crate) fn add_app(&self, name: &str, shape: (&str, i64, i64), secret: &str) {
        let sealed = self.seal(
            secret.as_bytes(),
            "totp_configurations",
            "secret",
            name,
            None,
        );
        self.conn
            .execute(
                "INSERT INTO totp_configurations
                   (created_at, username, issuer, algorithm, digits, period, secret)
                 VALUES ('2025-03-01 10:00:00.123456789+00:00', ?1, 'LosOS', ?2, ?3, ?4, ?5)",
                params![name, shape.0, shape.1, shape.2, sealed],
            )
            .expect("app");
    }

    /// A passkey, and its person's handle on its name when given.
    pub(crate) fn add_passkey(&self, key: &AutheliaPasskey<'_>) {
        let kid = base64::engine::general_purpose::STANDARD.encode(key.id);
        let sealed = self.seal(
            key.cose,
            "webauthn_credentials",
            "public_key",
            &kid,
            Some(key.rp_id),
        );
        self.conn
            .execute(
                "INSERT INTO webauthn_credentials
                   (created_at, last_used_at, rpid, username, description, kid, aaguid,
                    attachment, sign_count, legacy, discoverable, public_key)
                 VALUES ('2025-03-01 10:00:00+00:00', '2025-04-02 08:30:00.5+00:00',
                         ?1, ?2, ?3, ?4, NULL, 'platform', ?5, ?6, TRUE, ?7)",
                params![
                    key.rp_id,
                    key.name,
                    key.label,
                    kid,
                    key.sign_count,
                    key.legacy,
                    sealed
                ],
            )
            .expect("passkey");
        if let Some(handle) = key.handle {
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO webauthn_users (rpid, username, userid)
                     VALUES (?1, ?2, ?3)",
                    params![key.rp_id, key.name, handle],
                )
                .expect("user");
        }
    }
}
