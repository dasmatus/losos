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
    pub template: Template,
    pub user: &'a str,
}

impl TemplateCopy<'_> {
    /// Copy the template into the person's files.
    fn place<L: Losos + ?Sized>(self, losos: &mut L) -> anyhow::Result<Placed> {
        let placing = Placing::of(self.template);
        for folder in &placing.folders {
            let (status, _) = losos.cloud_request(&CloudRequest::Write(DavWrite::Folder {
                user: self.user,
                path: folder,
            }))?;
            Placing::folder_made(folder, status)?;
        }
        let (status, _) = losos.cloud_request(&CloudRequest::Write(placing.write(self.user)))?;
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
        let template = Template::from_id(&request.item_id).ok_or_else(Invalid::not_offered)?;
        let placed = TemplateCopy { template, user }.place(losos)?;
        let record = crate::store::cmd_install_for(losos, request, false, Some(user))?;
        let mut answer = serde_json::to_value(record)?;
        answer["cloudPath"] = placed.path.into();
        answer["keptExisting"] = placed.kept_existing.into();
        Ok(answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_put_never_replaces_and_names_the_person() {
        let bytes = DavWrite::NewFile {
            user: "notshared",
            path: "/Templates/Germany/a b.tmplt",
            body: "x",
        }
        .request(crate::pins::dav_path, crate::pins::KEY_CLIENT);
        assert!(
            bytes.starts_with(
                "PUT /remote.php/dav/files/notshared/Templates/Germany/a%20b.tmplt HTTP/1.1\r\n"
            ),
            "{bytes}"
        );
        assert!(bytes.contains("If-None-Match: *\r\n"));
        assert!(bytes.contains("X-Losos-Cloud-User: notshared\r\n"));
        assert!(bytes.ends_with("\r\n\r\nx"));
        let mkcol = DavWrite::Folder {
            user: "eve\r\nX: y",
            path: "/Templates",
        }
        .request(crate::pins::dav_path, crate::pins::KEY_CLIENT);
        assert!(
            mkcol.starts_with(
                "MKCOL /remote.php/dav/files/eve%0D%0AX%3A%20y/Templates/ HTTP/1.1\r\n"
            ),
            "{mkcol}"
        );
        assert!(mkcol.contains("X-Losos-Cloud-User: eveX: y\r\n"));
    }

    #[test]
    fn an_install_makes_the_folders_writes_once_and_keeps_a_copy_already_there() {
        let mut fake = crate::fake::FakeLosos::new();
        let request = InstallRequest {
            item_id: "template:losos:din-5008-form-b".into(),
            target: crate::store::InstallTarget::Box,
            assistant_slug: None,
            values: None,
            run_as: None,
        };
        fake.cloud_answers
            .extend([(201, Vec::new()), (405, Vec::new()), (201, Vec::new())]);
        let answer = TemplateCopy::install(&mut fake, &request, "notshared").expect("installs");
        assert_eq!(
            fake.cloud_calls,
            [
                "mkcol notshared /Templates",
                "mkcol notshared /Templates/Germany",
                "put notshared /Templates/Germany/Letter, DIN 5008 Form B.tmplt",
            ]
        );
        assert_eq!(answer["kind"], "template");
        assert_eq!(answer["keptExisting"], false);
        fake.cloud_answers
            .extend([(405, Vec::new()), (405, Vec::new()), (412, Vec::new())]);
        let again =
            TemplateCopy::install(&mut fake, &request, "notshared").expect("installs again");
        assert_eq!(again["keptExisting"], true);
        fake.cloud_answers.extend([(507, Vec::new())]);
        assert!(TemplateCopy::install(&mut fake, &request, "notshared").is_err());
        assert_eq!(fake.load_store().expect("store").installed.len(), 2);
        assert_eq!(again["cloudUser"], "notshared");
    }

    #[test]
    fn a_template_is_listed_and_removed_only_for_whoever_installed_it() {
        let mut fake = crate::fake::FakeLosos::new();
        let request = InstallRequest {
            item_id: "template:losos:din-5008-form-b".into(),
            target: crate::store::InstallTarget::Box,
            assistant_slug: None,
            values: None,
            run_as: None,
        };
        fake.cloud_answers
            .extend([(201, Vec::new()), (201, Vec::new()), (201, Vec::new())]);
        let alice = TemplateCopy::install(&mut fake, &request, "alice").expect("installs");
        let id = alice["id"].as_str().expect("id").to_string();
        let seen = |f: &mut crate::fake::FakeLosos, who| {
            crate::store::installed(f, who).expect("lists").total
        };
        assert_eq!(seen(&mut fake, "alice"), 1);
        assert_eq!(seen(&mut fake, "bob"), 0);
        assert!(crate::store::cmd_remove_as(&mut fake, &id, true, "bob").is_err());
        assert!(crate::store::cmd_remove_as(&mut fake, &id, false, "alice").is_ok());
    }
}
