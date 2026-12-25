//! What a person may do in a project.

use super::records::Project;
use crate::records::Permission;

/// The parts of the answer that need no database.
pub struct ProjectAccess;

impl ProjectAccess {
    /// What anyone signed in to the box may do in the project.
    #[must_use]
    pub fn open(project: &Project) -> Permission {
        if project.visibility == "internal" {
            Permission::Write
        } else {
            Permission::None
        }
    }

    /// A token is held to its scopes: `best` is what its person may do,
    /// `reads` and `writes` what the token's scopes allow.
    #[must_use]
    pub fn scoped(best: Permission, reads: bool, writes: bool) -> Permission {
        if best >= Permission::Write && !writes {
            Permission::Read.min(best)
        } else if !reads {
            Permission::None
        } else {
            best
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_does_no_more_than_its_scopes() {
        let held = |best, reads, writes| ProjectAccess::scoped(best, reads, writes);
        assert_eq!(held(Permission::Admin, true, true), Permission::Admin);
        assert_eq!(held(Permission::Admin, true, false), Permission::Read);
        assert_eq!(held(Permission::Read, true, false), Permission::Read);
        assert_eq!(held(Permission::Read, false, false), Permission::None);
    }
}
