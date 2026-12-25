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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Thumbnail {
    pub file: i64,
    pub size: u32,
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
mod tests {
    use super::*;

    #[test]
    fn a_person_sees_only_their_own_account() {
        let ask = |path: &str| ClientAsk::of("GET", path, "", "eva");
        assert_eq!(ask("/ocs/v2.php/cloud/user"), Some(ClientAsk::Account));
        assert_eq!(ask("/ocs/v1.php/cloud/users/eva"), Some(ClientAsk::Account));
        assert_eq!(
            ask("/ocs/v1.php/cloud/users/bob"),
            Some(ClientAsk::OtherAccount)
        );
        assert_eq!(ask("/ocs/v2.php/cloud/groups"), None);
        assert_eq!(
            ClientAsk::of("POST", "/ocs/v2.php/cloud/user", "", "eva"),
            None
        );
    }

    #[test]
    fn a_thumbnail_is_as_large_as_its_longer_side() {
        let read = Thumbnail::read;
        let thumbnail = |file, size| Some(Thumbnail { file, size });
        assert_eq!(read("fileId=7&x=64&y=512"), thumbnail(7, 512));
        assert_eq!(read("fileId=7&x=64"), thumbnail(7, 256));
        assert_eq!(read("x=64&y=64"), None);
        assert_eq!(read("fileId=a"), None);
    }
}
