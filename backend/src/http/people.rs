//! The people of the box: who they are, what they may do, and moderation.

// Only while the box signs people in itself (`People::headers`,
// `LOSOS_IDENTITY=losos-login`); a box whose sign-in runs elsewhere lists
// nobody and changes nothing here. Roles are bundles of the groups
// sections.json reads (`crate::roles`); moderation is reports, mutes,
// suspensions and a log (`crate::moderation`). Both stay in this daemon,
// beside the people file they write and the sign-in they decide.

pub(super) mod access;
pub(super) mod groups;
pub(super) mod list;
pub(super) mod moderation;
pub(super) mod remove;
pub(super) mod reports;
pub(super) mod roles;
pub(super) mod rules;
pub(super) mod shared;
pub(super) mod standing;
pub(super) mod vouch;
