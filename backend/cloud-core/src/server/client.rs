//! What the apps ask of a signed-in person: who they are, their app
//! password, and thumbnails.

/// One request of an app's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientAsk {
    /// The person's own account.
    Account,
    /// Somebody else's, which is not given out.
    OtherAccount,
    MintPassword,
    DropPassword,
    /// A thumbnail; `None` when the query names no file.
    Preview(Option<Thumbnail>),
}

/// The picture a preview shows, and how large.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Thumbnail {
    file: i64,
    size: u32,
}

impl ClientAsk {
    #[must_use]
    pub fn of(method: &str, path: &str, query: &str, login: &str) -> Option<ClientAsk> {
        let other = |path: &str| {
            path.strip_prefix("/ocs/v1.php/cloud/users/")
                .or_else(|| path.strip_prefix("/ocs/v2.php/cloud/users/"))
                .and_then(|rest| rest.rsplit('/').next().map(|id| id == login))
        };
        match (method, path) {
            ("GET", "/ocs/v1.php/cloud/user" | "/ocs/v2.php/cloud/user") => {
                Some(ClientAsk::Account)
            }
            ("GET", "/ocs/v2.php/core/getapppassword") => Some(ClientAsk::MintPassword),
            ("DELETE", "/ocs/v2.php/core/apppassword") => Some(ClientAsk::DropPassword),
            ("GET", "/index.php/core/preview" | "/index.php/core/preview.png") => {
                Some(ClientAsk::Preview(Thumbnail::read(query)))
            }
            ("GET", path) => other(path).map(|own| {
                if own {
                    ClientAsk::Account
                } else {
                    ClientAsk::OtherAccount
                }
            }),
            _ => None,
        }
    }
}

impl Thumbnail {
    /// Thumbnails as the apps ask for them: `fileId=&x=&y=`.
    #[must_use]
    pub fn read(query: &str) -> Option<Thumbnail> {
        let value = |key: &str| {
            query
                .split('&')
                .filter_map(|part| part.split_once('='))
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value)
        };
        let side = |key: &str| {
            value(key)
                .and_then(|side| side.parse::<u32>().ok())
                .unwrap_or(256)
        };
        Some(Thumbnail {
            file: value("fileId")?.parse().ok()?,
            size: side("x").max(side("y")),
        })
    }
}

#[cfg(test)]
mod tests;
