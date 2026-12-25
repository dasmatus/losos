//! What this box tells the store's rules: the sides it shares, the names
//! its own skills take, and times as chrono reads and writes them.

use chrono::{DateTime, SecondsFormat, Utc};

use super::{Accounts, Sides, SkillRules, Taken};
use crate::losos::Losos;
use crate::model::Settings;
use losos_state_core::percent::PercentEncode;

/// The box a store command runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnBox;

impl OnBox {
    /// The open accounts of the box behind `losos`.
    ///
    /// # Errors
    /// The box's settings cannot be read.
    pub fn accounts<L: Losos + ?Sized>(losos: &mut L) -> anyhow::Result<Accounts> {
        let written = losos.read_overrides()?;
        let settings = crate::overrides::Overrides::new(&written).settings();
        Ok(Self::sharing(&settings))
    }

    /// The accounts `settings` open.
    fn sharing(settings: &Settings) -> Accounts {
        Accounts::of(
            Sides::build()
                .storage(settings.sharing_my_storage().on())
                .cluster(settings.cluster_enable().on())
                .locally(settings.sharing_locally().on())
                .done(),
        )
    }

    /// The names nothing in the store may repeat.
    pub(super) fn taken() -> Taken {
        let skills = crate::tag::Skill::predefined();
        Taken::with_skills(skills.iter().map(|skill| skill.slug().as_str()))
    }

    /// What a read of a skills repository needs.
    pub(crate) fn skill_rules() -> SkillRules {
        SkillRules::new(Self::taken(), str::percent_encoded)
    }

    /// `expiresAt` of a share as the store keeps it, or nothing when it is
    /// not an RFC 3339 time.
    #[must_use]
    pub fn read_time(raw: &str) -> Option<String> {
        let when = DateTime::parse_from_rfc3339(raw).ok()?;
        Some(when.to_rfc3339_opts(SecondsFormat::Secs, true))
    }

    pub(super) fn iso_time(secs: u64) -> String {
        DateTime::<Utc>::from_timestamp(i64::try_from(secs).unwrap_or(i64::MAX), 0).map_or_else(
            || "1970-01-01T00:00:00Z".into(),
            |when| when.to_rfc3339_opts(SecondsFormat::Secs, true),
        )
    }

    pub(super) fn is_over(when: &str, now_secs: u64) -> bool {
        DateTime::parse_from_rfc3339(when)
            .is_ok_and(|end| u64::try_from(end.timestamp()).is_ok_and(|end| end < now_secs))
    }
}
