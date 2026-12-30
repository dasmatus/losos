//! What stops a person at a section: a lock on their account, or a section
//! that is not theirs.

use losos_people_core::group::Group;
use losos_people_core::person::Person;
use losos_people_core::sections::SectionTable;

/// Why a person does not reach a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closed {
    /// A rule of LosOS Login holds them to their own account until they
    /// comply.
    Locked,
    /// None of their groups opens it.
    Outside,
}

impl Closed {
    /// Whether, and why, `section` is closed to `person` for `method`.
    // A locked person reaches what every signed-in page reads and their own
    // account, whatever their groups say about it.
    #[must_use]
    pub fn to(table: &SectionTable, person: &Person, method: &str, section: &str) -> Option<Self> {
        let locked = Group::Locked.is_in(person.groups());
        if locked && !matches!(section, "account" | "signed-in" | "public") {
            return Some(Self::Locked);
        }
        let own_account = locked && section == "account";
        (!own_account && !table.allows(person, method, section)).then_some(Self::Outside)
    }

    /// The sentence the person reads.
    #[must_use]
    pub fn sentence(self) -> &'static str {
        match self {
            Self::Locked => "finish what LosOS Login asks of your account first",
            Self::Outside => "your account cannot use this part of the box",
        }
    }
}
