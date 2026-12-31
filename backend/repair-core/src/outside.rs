//! Addresses of other machines inside a value.

use alloc::vec::Vec;

/// A value, read for the places it leads to.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Outside<'a>(&'a str);

impl<'a> Outside<'a> {
    pub(crate) fn of(value: &'a str) -> Self {
        Self(value)
    }

    /// Whether every place it names is already in `before`, or is on the box.
    pub(crate) fn is_known(self, before: &str) -> bool {
        let words = self
            .0
            .split(|letter: char| !(letter.is_alphanumeric() || matches!(letter, '.' | '-' | '_')));
        let named = words.filter(|word| Self::is_named(word));
        let hosts = self.hosts().filter(|host| Self::is_odd(host));
        named.chain(hosts).all(|place| before.contains(place))
    }

    /// The host of each URL.
    fn hosts(self) -> impl Iterator<Item = &'a str> {
        self.0.split("://").skip(1).map(|rest| {
            let end = rest
                .find(['/', '?', '#', ' ', ',', '"'])
                .unwrap_or(rest.len());
            let place = &rest[..end];
            place.rsplit_once('@').map_or(place, |(_, host)| host)
        })
    }

    /// An address written as one number, or an IPv6 address.
    fn is_odd(host: &str) -> bool {
        let name = host.split(':').next().unwrap_or_default();
        host.starts_with('[')
            || host.matches(':').count() > 1
            || name.starts_with("0x")
            || (!name.is_empty() && name.chars().all(|letter| letter.is_ascii_digit()))
    }

    /// A domain name or an IPv4 address of another machine. A file name with
    /// a usual ending is neither.
    fn is_named(word: &str) -> bool {
        let word = word.trim_matches(['.', '-']);
        let parts: Vec<&str> = word.split('.').collect();
        let Some(last) = parts.last().filter(|_| parts.len() > 1) else {
            return false;
        };
        if parts.len() == 4 && parts.iter().all(|part| part.parse::<u8>().is_ok()) {
            return !matches!(word, "127.0.0.1" | "0.0.0.0");
        }
        let is_file = matches!(
            *last,
            "yaml"
                | "yml"
                | "json"
                | "conf"
                | "cnf"
                | "cfg"
                | "toml"
                | "ini"
                | "db"
                | "sqlite"
                | "js"
                | "php"
                | "log"
                | "txt"
                | "xml"
                | "sock"
                | "lock"
                | "acl"
        );
        let is_ending = last.starts_with("xn--") || last.chars().all(char::is_alphabetic);
        last.chars().count() > 1 && is_ending && !is_file
    }
}
