//! The images of a Compose file, each read into its registry, repository
//! and tag.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{borrow::ToOwned, format};

use serde_json::Value;

use super::{Kept, Registry};

/// One image of a known public registry. That the image itself is public is
/// for [`super::Probe`] to prove.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(repository, tag), copy(registry))]
pub struct Image {
    registry: Registry,
    repository: String,
    /// The tag or the digest.
    tag: String,
}

impl Image {
    /// Read `written` the way Docker does.
    ///
    /// # Errors
    /// It is no image, or its registry is not a known public one.
    pub fn parse(written: &str) -> Result<Self, Kept> {
        let refused = || Kept::PrivateRegistry(written.to_owned());
        if written.is_empty() || !written.chars().all(Self::is_letter) {
            return Err(refused());
        }
        let (name, digest) = match written.split_once('@') {
            Some((name, digest)) => (name, Some(digest)),
            None => (written, None),
        };
        let (host, path) = match name.split_once('/') {
            Some((first, rest)) if Self::is_host(first) => (first, rest),
            _ => ("docker.io", name),
        };
        if digest.is_some_and(|digest| !Self::is_digest(digest)) {
            return Err(refused());
        }
        let registry = Registry::named(host).ok_or_else(refused)?;
        let (path, tag) = path.split_once(':').unwrap_or((path, "latest"));
        if !Self::is_path(path) || tag.is_empty() || tag.contains([':', '/']) {
            return Err(refused());
        }
        let official = registry == Registry::DockerHub && !path.contains('/');
        Ok(Self {
            registry,
            repository: if official {
                format!("library/{path}")
            } else {
                path.to_owned()
            },
            tag: digest.unwrap_or(tag).to_string(),
        })
    }

    /// `sha256:` and hex. Anything else after an `@` may be an address with
    /// a password before it.
    fn is_digest(digest: &str) -> bool {
        digest.strip_prefix("sha256:").is_some_and(|hex| {
            !hex.is_empty() && hex.chars().all(|letter| letter.is_ascii_hexdigit())
        })
    }

    /// The part before the first slash is a host when it has a dot or a
    /// colon, is `localhost`, or has a capital letter, as in Docker.
    fn is_host(first: &str) -> bool {
        first == "localhost"
            || first.contains(['.', ':'])
            || first.chars().any(|letter| letter.is_ascii_uppercase())
    }

    fn is_letter(letter: char) -> bool {
        letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_' | '/' | ':' | '@' | '-')
    }

    fn is_path(path: &str) -> bool {
        path.split('/').all(|part| {
            part.starts_with(|first: char| first.is_ascii_lowercase() || first.is_ascii_digit())
                && part.chars().all(|letter| {
                    letter.is_ascii_lowercase()
                        || letter.is_ascii_digit()
                        || matches!(letter, '.' | '_' | '-')
                })
                && !part.contains("..")
        })
    }
}

/// Every image of one Compose file.
pub struct Images;

impl Images {
    /// The images of `compose`, all of them from known public registries.
    ///
    /// # Errors
    /// One service builds its image, names none, or takes it from a file or
    /// from any other registry.
    pub fn of(compose: &Value) -> Result<Vec<Image>, Kept> {
        if let Some(brought) = compose.pointer("/x-losos/images") {
            if !brought.is_null() {
                return Err(Kept::Local("x-losos.images".into()));
            }
        }
        let services = compose
            .get("services")
            .and_then(Value::as_object)
            .filter(|services| !services.is_empty())
            .ok_or(Kept::NoImages)?;
        services
            .iter()
            .map(|(name, service)| Self::one(name, service))
            .collect()
    }

    fn one(name: &str, service: &Value) -> Result<Image, Kept> {
        if service.get("build").is_some() || service.get("extends").is_some() {
            return Err(Kept::Local(name.to_owned()));
        }
        let written = service
            .get("image")
            .and_then(Value::as_str)
            .ok_or(Kept::NoImages)?;
        if written.starts_with("losos") {
            return Err(Kept::Local(written.to_owned()));
        }
        Image::parse(written)
    }
}
