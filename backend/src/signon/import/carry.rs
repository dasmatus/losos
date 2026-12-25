//! One run of the import: Authelia's database and key on one side, LosOS
//! Login's factor tables and sealing key on the other.

use super::key::{AutheliaKey, Scheme};
use super::report::Report;
use super::source::Source;
use crate::signon::factor::rows::Rows;
use crate::signon::factor::seal::SealKey;

/// The run.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub struct Carry {
    source: Source,
    key: AutheliaKey,
    seal: SealKey,
    now: u64,
    schema: i64,
}

impl Carry {
    /// A run over `source` with Authelia's key `material`, sealing under
    /// `seal`, at `now` (seconds since the epoch).
    ///
    /// # Errors
    /// When the schema cannot be read, or the key misses Authelia's check.
    pub fn new(source: Source, material: &[u8], seal: SealKey, now: u64) -> anyhow::Result<Carry> {
        let schema = source.version()?;
        let key = AutheliaKey::new(material, Scheme::of(schema))?;
        if let Some(check) = source.check()? {
            let aad = key.scheme().aad("encryption", "value", "check", None);
            if key.open(&check, &aad).is_none() {
                anyhow::bail!("the key given does not open Authelia's database");
            }
        }
        Ok(Carry {
            source,
            key,
            seal,
            now,
            schema,
        })
    }

    /// Carry every factor into `rows`; the caller commits or rolls back.
    ///
    /// # Errors
    /// When either database fails, or a secret cannot be sealed.
    pub fn run(&self, rows: &Rows<'_>) -> anyhow::Result<Report> {
        let mut report = Report::default().with_schema(self.schema);
        self.apps(rows, &mut report)?;
        self.passkeys(rows, &mut report)?;
        Ok(report)
    }
}
