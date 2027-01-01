//! The address of a repository, or of whoever has several, as a person
//! writes it.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// A site and a path on it, both checked, so that nothing else gets into a
/// question for curl or git.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Address {
    /// The name, and the port when it has its own.
    host: String,
    path: String,
}

impl Address {
    /// What `text` names: a page of it, what a clone takes, or
    /// `owner/name` for a repository on GitHub.
    #[must_use]
    pub fn parse(text: &str) -> Option<Address> {
        let text = text.trim();
        let (scheme, rest) = text.split_once("://").unwrap_or(("", text));
        if !matches!(scheme, "" | "https" | "http" | "ssh" | "git") {
            return None;
        }
        let bare = rest.strip_prefix("git@").unwrap_or(rest);
        let end = bare.find(['?', '#']).unwrap_or(bare.len());
        let (first, path) = if scheme.is_empty() && bare != rest {
            bare[..end].split_once(':')?
        } else {
            bare[..end].split_once('/').unwrap_or((&bare[..end], ""))
        };
        if scheme.is_empty() && bare == rest && !first.contains('.') {
            // A bare word could be anything.
            return Self::new("github.com", &bare[..end]).filter(|known| known.path.contains('/'));
        }
        // The port of ssh is no use over https.
        let host = match scheme {
            "ssh" | "git" => first.split(':').next()?,
            _ => first,
        };
        Self::new(host, path)
    }

    /// The same once it is clean; `None` when it cannot be.
    #[must_use]
    pub fn new(host: &str, path: &str) -> Option<Address> {
        let host = host.to_ascii_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host).to_owned();
        // GitLab puts the pages of a project below `/-/`.
        let parts: Vec<&str> = path
            .split('/')
            .filter(|part| !part.is_empty())
            .take_while(|part| *part != "-")
            .collect();
        let fits = !parts.is_empty() && parts.iter().all(|part| Self::is_part(part));
        let address = Address {
            path: parts.join("/"),
            host,
        };
        (fits && address.path.len() <= 500 && Self::is_host(&address.host)).then_some(address)
    }

    fn is_host(host: &str) -> bool {
        let (name, port) = host.split_once(':').unwrap_or((host, "443"));
        let label = |part: &str| {
            !part.is_empty()
                && !part.starts_with('-')
                && part
                    .chars()
                    .all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
        };
        name.len() <= 253
            && name.contains('.')
            && name.split('.').all(label)
            && port.parse::<u16>().is_ok_and(|number| number > 0)
    }

    fn is_part(part: &str) -> bool {
        !part.starts_with(['.', '-'])
            && part
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || "-_.~+".contains(letter))
    }
}

#[cfg(test)]
mod tests;
