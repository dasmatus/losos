//! Installing a template: the file goes into the person's LosOS Cloud over
//! its socket ([`Placing`] says which writes), then the store records the
//! install like any other item.

use super::{DavWrite, Placed, Placing, Template};
use crate::losos::Losos;
use crate::pins::CloudRequest;
use crate::store::{InstallRequest, Invalid};

/// A template on its way into one person's LosOS Cloud.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemplateCopy<'a> {
    template: Template,
    user: &'a str,
}

impl TemplateCopy<'_> {
    /// Copy the template into the person's files.
    fn place<L: Losos + ?Sized>(self, losos: &mut L) -> anyhow::Result<Placed> {
        let placing = Placing::of(self.template);
        for folder in placing.folders() {
            let (status, _) = losos.cloud_request(&CloudRequest::Write(&DavWrite::Folder {
                user: self.user,
                path: folder,
            }))?;
            Placing::folder_made(folder, status)?;
        }
        let (status, _) = losos.cloud_request(&CloudRequest::Write(&placing.write(self.user)))?;
        Ok(placing.landed(status)?)
    }

    /// `POST /api/store/install` for a template: the copy first, then the
    /// store's record, so a failed copy records nothing. The answer is the
    /// record with `cloudPath` and `keptExisting` added.
    pub(crate) fn install<L: Losos + ?Sized>(
        losos: &mut L,
        request: &InstallRequest,
        user: &str,
    ) -> anyhow::Result<serde_json::Value> {
        let template = Template::from_id(request.item_id()).ok_or_else(Invalid::not_offered)?;
        let placed = TemplateCopy { template, user }.place(losos)?;
        let record = crate::store::cmd_install_for(losos, request, false, Some(user))?;
        let mut answer = serde_json::to_value(record)?;
        answer["cloudPath"] = placed.path().clone().into();
        answer["keptExisting"] = placed.kept_existing().into();
        Ok(answer)
    }
}

#[cfg(test)]
mod tests;
