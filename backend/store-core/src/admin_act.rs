//! What only an administrator may do in the store: each changes the whole box.

use crate::Forbidden;

/// One change to the box itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AdminAct {
    InstallService,
    RemoveService,
    ChangeService,
    Share,
    Revoke,
}

impl AdminAct {
    fn sentence(self) -> &'static str {
        match self {
            Self::InstallService => "only an administrator can install a service on this box",
            Self::RemoveService => "only an administrator can remove a service from this box",
            Self::ChangeService => "only an administrator can change a service on this box",
            Self::Share => "only an administrator can share a store item from this box",
            Self::Revoke => "only an administrator can revoke a store share on this box",
        }
    }

    /// Whether the caller, an administrator or not, may do this.
    /// # Errors
    /// The caller is not an administrator.
    pub fn allow(self, admin: bool) -> Result<(), Forbidden> {
        if admin {
            Ok(())
        } else {
            Err(Forbidden::new(self.sentence().into()))
        }
    }
}
