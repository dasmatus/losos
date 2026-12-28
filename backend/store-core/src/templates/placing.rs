//! Copying a template into a person's LosOS Cloud: `MKCOL` for each folder
//! and one `PUT` with `If-None-Match: *`, so a copy the person already has,
//! and may have changed, is never replaced.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::{DavWrite, Template};

/// Where one template goes.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(folders))]
pub struct Placing {
    /// The folders to make, the outermost first.
    folders: Vec<String>,
    path: String,
    body: &'static str,
}

/// Where the copy landed, for the answer.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Placed {
    path: String,
    kept_existing: bool,
}

/// LosOS Cloud answered with a status that is neither done nor there already.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NotTaken {
    #[error("LosOS Cloud did not make the folder {folder}: {status}")]
    Folder { folder: String, status: u16 },
    #[error("LosOS Cloud did not take the template: {status}")]
    File { status: u16 },
}

impl Placing {
    #[must_use]
    pub fn of(template: Template) -> Self {
        let (folder, file) = template.cloud_path();
        let folders = folder
            .split('/')
            .scan(String::new(), |outer, part| {
                outer.push('/');
                outer.push_str(part);
                Some(outer.clone())
            })
            .collect();
        Self {
            folders,
            path: format!("/{folder}/{file}"),
            body: template.entry().body,
        }
    }

    /// Read the answer to making `folder`; 405 says it is there already.
    ///
    /// # Errors
    /// The folder was not made.
    pub fn folder_made(folder: &str, status: u16) -> Result<(), NotTaken> {
        if matches!(status, 201 | 405) {
            Ok(())
        } else {
            Err(NotTaken::Folder {
                folder: folder.to_string(),
                status,
            })
        }
    }

    /// The write of the copy itself into `user`'s files.
    #[must_use]
    pub fn write<'a>(&'a self, user: &'a str) -> DavWrite<'a> {
        DavWrite::NewFile {
            user,
            path: &self.path,
            body: self.body,
        }
    }

    /// Read the answer to [`Self::write`]; 412 says a copy is there already.
    ///
    /// # Errors
    /// The copy was not taken.
    pub fn landed(self, status: u16) -> Result<Placed, NotTaken> {
        let kept_existing = match status {
            201 | 204 => false,
            412 => true,
            status => return Err(NotTaken::File { status }),
        };
        Ok(Placed {
            path: self.path,
            kept_existing,
        })
    }
}
