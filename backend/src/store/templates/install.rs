//! Installing a template: the file goes into the person's LosOS Cloud,
//! then the store records the install like any other item.
//!
//! The write is plain WebDAV over LosOS Cloud's socket, as nginx would send
//! it for the signed-in person: `MKCOL` for each folder (405 when it is
//! there already) and one `PUT` with `If-None-Match: *`, so a copy the
//! person already has, and may have changed, is never replaced (412).

use super::Template;
use crate::losos::Losos;
use crate::pins::{dav_path, CloudRequest};
use crate::store::{InstallRequest, Invalid, StoreInstalled, StoreKind};

/// One WebDAV write into LosOS Cloud.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DavWrite<'a> {
    /// `MKCOL`: make one folder.
    Folder { user: &'a str, path: &'a str },
    /// `PUT` of a file that must not exist yet.
    NewFile {
        user: &'a str,
        path: &'a str,
        body: &'a str,
    },
}

impl DavWrite<'_> {
    /// The request's bytes, in the shape of [`crate::pins::request_bytes`].
    pub fn request(&self) -> String {
        let clean = |v: &str| v.chars().filter(|c| !c.is_control()).collect::<String>();
        let (head, user, body) = match self {
            DavWrite::Folder { user, path } => {
                (format!("MKCOL {}", dav_path(user, path)), user, "")
            }
            DavWrite::NewFile { user, path, body } => {
                let target = dav_path(user, path);
                (format!("PUT {}", target.trim_end_matches('/')), user, *body)
            }
        };
        let mut out = format!("{head} HTTP/1.1\r\nHost: localhost\r\n");
        out.push_str(&format!("X-Losos-Cloud-User: {}\r\n", clean(user)));
        if matches!(self, DavWrite::NewFile { .. }) {
            out.push_str("If-None-Match: *\r\nContent-Type: text/markdown; charset=utf-8\r\n");
        }
        out.push_str(&format!("Content-Length: {}\r\n", body.len()));
        out.push_str(&format!("User-Agent: {}\r\n", crate::pins::KEY_CLIENT));
        out.push_str("Connection: close\r\n\r\n");
        out.push_str(body);
        out
    }

    /// A short line for the fake backend's log of calls.
    pub fn describe(&self) -> String {
        match self {
            DavWrite::Folder { user, path } => format!("mkcol {user} {path}"),
            DavWrite::NewFile { user, path, .. } => format!("put {user} {path}"),
        }
    }
}

impl StoreInstalled {
    /// Whether the person whose LosOS Cloud is `viewer` sees this record:
    /// a template only by whoever it was copied for (an older record, with
    /// no name, was the owner's), everything else by everyone.
    pub fn seen_by(&self, viewer: &str) -> bool {
        self.kind != StoreKind::Template
            || self
                .cloud_user
                .as_deref()
                .unwrap_or(crate::setup::DEFAULT_ADMIN_USER)
                == viewer
    }
}

/// Where the copy landed, for the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    pub path: String,
    pub kept_existing: bool,
}

impl Template {
    /// Copy this template into `user`'s LosOS Cloud.
    pub fn place<L: Losos + ?Sized>(self, l: &mut L, user: &str) -> anyhow::Result<Placed> {
        let (folder, file) = self.cloud_path();
        for depth in folder.split('/').scan(String::new(), |acc, part| {
            acc.push('/');
            acc.push_str(part);
            Some(acc.clone())
        }) {
            let (status, _) = l.cloud_request(&CloudRequest::Write(DavWrite::Folder {
                user,
                path: &depth,
            }))?;
            if !matches!(status, 201 | 405) {
                anyhow::bail!("LosOS Cloud did not make the folder {depth}: {status}");
            }
        }
        let path = format!("/{folder}/{file}");
        let put = DavWrite::NewFile {
            user,
            path: &path,
            body: self.entry().body,
        };
        match l.cloud_request(&CloudRequest::Write(put))?.0 {
            201 | 204 => Ok(Placed {
                path,
                kept_existing: false,
            }),
            412 => Ok(Placed {
                path,
                kept_existing: true,
            }),
            status => anyhow::bail!("LosOS Cloud did not take the template: {status}"),
        }
    }
}

impl Template {
    /// `POST /api/store/install` for a template: the copy first, then the
    /// store's record, so a failed copy records nothing. The answer is the
    /// record with `cloudPath` and `keptExisting` added.
    pub fn install<L: Losos + ?Sized>(
        l: &mut L,
        request: &InstallRequest,
        user: &str,
    ) -> anyhow::Result<serde_json::Value> {
        let template = Template::from_id(&request.item_id).ok_or_else(|| {
            anyhow::Error::new(Invalid("the catalog no longer offers that item".into()))
        })?;
        let placed = template.place(l, user)?;
        let record: StoreInstalled = crate::store::cmd_install_for(l, request, false, Some(user))?;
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
        .request();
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
        .request();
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
        let mut f = crate::fake::FakeLosos::new();
        let request = InstallRequest {
            item_id: "template:losos:din-5008-form-b".into(),
            target: crate::store::InstallTarget::Box,
            assistant_slug: None,
            values: None,
        };
        f.cloud_answers
            .extend([(201, Vec::new()), (405, Vec::new()), (201, Vec::new())]);
        let answer = Template::install(&mut f, &request, "notshared").expect("installs");
        assert_eq!(
            f.cloud_calls,
            [
                "mkcol notshared /Templates",
                "mkcol notshared /Templates/Germany",
                "put notshared /Templates/Germany/Letter, DIN 5008 Form B.tmplt",
            ]
        );
        assert_eq!(answer["kind"], "template");
        assert_eq!(answer["keptExisting"], false);
        f.cloud_answers
            .extend([(405, Vec::new()), (405, Vec::new()), (412, Vec::new())]);
        let again = Template::install(&mut f, &request, "notshared").expect("installs again");
        assert_eq!(again["keptExisting"], true);
        f.cloud_answers.extend([(507, Vec::new())]);
        assert!(Template::install(&mut f, &request, "notshared").is_err());
        assert_eq!(f.load_store().expect("store").installed.len(), 2);
        assert_eq!(again["cloudUser"], "notshared");
    }

    #[test]
    fn a_template_is_listed_and_removed_only_for_whoever_installed_it() {
        let mut f = crate::fake::FakeLosos::new();
        let request = InstallRequest {
            item_id: "template:losos:din-5008-form-b".into(),
            target: crate::store::InstallTarget::Box,
            assistant_slug: None,
            values: None,
        };
        f.cloud_answers
            .extend([(201, Vec::new()), (201, Vec::new()), (201, Vec::new())]);
        let alice = Template::install(&mut f, &request, "alice").expect("installs");
        let id = alice["id"].as_str().expect("id").to_string();
        let seen = |f: &mut crate::fake::FakeLosos, who| {
            crate::store::installed(f, who).expect("lists").total
        };
        assert_eq!(seen(&mut f, "alice"), 1);
        assert_eq!(seen(&mut f, "bob"), 0);
        assert!(crate::store::cmd_remove_as(&mut f, &id, true, "bob").is_err());
        assert!(crate::store::cmd_remove_as(&mut f, &id, false, "alice").is_ok());
    }
}
