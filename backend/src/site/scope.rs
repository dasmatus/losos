//! Who may set which options on `/api/site`.

use super::is_site;
use crate::options::{OptionDoc, Rejected};

/// Who asks on this route, and so which options it covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    /// The apps section: [`super::OPTIONS`].
    Apps,
    /// The gateway this box joined: every option the document marks managed.
    Gateway,
}

impl Scope {
    pub(super) fn covers(self, option: &OptionDoc) -> bool {
        match self {
            Self::Apps => is_site(option.name()),
            Self::Gateway => option.managed(),
        }
    }

    /// Why `name` is refused, for the caller.
    pub(super) fn refusal(self, name: &str) -> Rejected {
        Rejected::new(match self {
            Self::Apps => format!(
                "losos.{name} is not a setting of LosOS Cloud or LosOS Repos, or an AI switch"
            ),
            Self::Gateway => {
                format!("losos.{name} is set on the box itself, not by its edge gateway")
            }
        })
    }

    /// A gateway's value ends up in this box's configuration, so one that
    /// carries a character Nix or a shell gives a meaning to is refused.
    pub(super) fn plain(self, raw: &str) -> bool {
        self == Self::Apps || !raw.contains(['\\', ';', '{', '}', '`', '$'])
    }
}
