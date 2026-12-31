//! Which text of a service may be shown as it is. Anything not known to be
//! harmless is hidden behind a placeholder.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};

use super::known_word::KnownWord;
use super::secret::Secret;
use super::Veil;

/// Shows the values of one service's settings.
pub(crate) struct SafeValue<'a> {
    veil: &'a mut Veil,
}

impl<'a> SafeValue<'a> {
    pub(crate) fn new(veil: &'a mut Veil) -> Self {
        Self { veil }
    }

    /// The value of the setting `name`, as OpenCode may read it.
    pub(crate) fn of(&mut self, name: &str, value: &str) -> String {
        if value.is_empty() {
            return String::new();
        }
        let is_file = name.ends_with("_FILE") && KnownWord::is_system_path(value);
        if Secret::named(name).is_likely() && !is_file && !KnownWord::is_switch(value) {
            return self.hide(value, true);
        }
        if let Some((scheme, rest)) = value.split_once("://") {
            return self.address(name, scheme, rest);
        }
        self.plain(value).unwrap_or_else(|| self.hide(value, false))
    }

    /// One word of a command: `before` is the word in front of it.
    pub(crate) fn word(&mut self, before: &str, word: &str) -> String {
        if let Some((flag, value)) = word.split_once('=') {
            if Self::is_flag(flag) {
                return format!("{flag}={}", self.of(flag, value));
            }
        }
        if Self::is_flag(word) {
            return word.to_owned();
        }
        if !before.starts_with('-') && KnownWord::is_verb(word) {
            return word.to_owned();
        }
        self.of(before, word)
    }

    /// A path inside the container.
    pub(crate) fn path(&mut self, path: &str) -> String {
        if KnownWord::is_plain_path(path) {
            path.to_owned()
        } else {
            self.hide(path, false)
        }
    }

    /// `--name`, `-n`: letters and dashes, with no value stuck to it.
    fn is_flag(word: &str) -> bool {
        let name = word.trim_start_matches('-');
        word.starts_with('-')
            && !name.is_empty()
            && (word.starts_with("--") || name.len() == 1)
            && name
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || matches!(letter, '-' | '_' | '.'))
    }

    /// Text that says nothing about anyone.
    fn plain(&self, value: &str) -> Option<String> {
        if KnownWord::is_switch(value)
            || KnownWord::is_common(value)
            || value.parse::<u16>().is_ok()
        {
            return Some(value.to_owned());
        }
        if value.starts_with('/') {
            return KnownWord::is_system_path(value).then(|| value.to_owned());
        }
        self.host(value)
    }

    /// A host with or without a port, when it is the service itself or
    /// another one of the app.
    fn host(&self, value: &str) -> Option<String> {
        let (host, port) = match value.rsplit_once(':') {
            Some((host, port)) if port.parse::<u16>().is_ok() => (host, format!(":{port}")),
            _ => (value, String::new()),
        };
        if matches!(
            host,
            "" | "localhost" | "127.0.0.1" | "0.0.0.0" | "[::1]" | "[::]" | "*"
        ) {
            return Some(value.to_owned());
        }
        self.veil
            .service(host)
            .map(|alias| format!("{alias}{port}"))
    }

    /// `scheme://user:password@host:port/path?query`, each part on its own.
    fn address(&mut self, name: &str, scheme: &str, rest: &str) -> String {
        let plain = scheme.len() <= 16
            && scheme
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || matches!(letter, '+' | '-'));
        if !plain {
            return self.hide(&format!("{scheme}://{rest}"), true);
        }
        let split = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (place, tail) = rest.split_at(split);
        let (person, host) = match place.rsplit_once('@') {
            Some((person, host)) => (Some(person), host),
            None => (None, place),
        };
        let mut shown = format!("{scheme}://");
        if let Some(person) = person {
            let (user, password) = person.split_once(':').unwrap_or((person, ""));
            shown.push_str(&self.plain(user).unwrap_or_else(|| self.hide(user, false)));
            if !password.is_empty() {
                shown.push(':');
                shown.push_str(&self.hide(password, true));
            }
            shown.push('@');
        }
        let host_shown = self.host(host).unwrap_or_else(|| self.hide(host, false));
        shown.push_str(&host_shown);
        shown.push_str(&self.tail(name, tail));
        shown
    }

    /// What follows the host: usually a database's name.
    fn tail(&mut self, name: &str, tail: &str) -> String {
        let Some(path) = tail.strip_prefix('/') else {
            return if tail.is_empty() {
                String::new()
            } else {
                self.hide(tail, true)
            };
        };
        if path.is_empty() || path.contains(['?', '#']) {
            return if path.is_empty() {
                "/".to_string()
            } else {
                self.hide(tail, true)
            };
        }
        let shown = if Secret::named(name).is_likely() {
            None
        } else {
            self.plain(path)
        };
        format!("/{}", shown.unwrap_or_else(|| self.hide(path, false)))
    }

    fn hide(&mut self, value: &str, secret: bool) -> String {
        let about = match (secret, value.chars().count()) {
            (true, 0..8) => "a secret, shorter than 8 characters",
            (true, 8..32) => "a secret, 8 to 31 characters",
            (true, _) => "a secret, 32 characters or more",
            (false, _) if value.contains('@') => "an email address",
            (false, _) if value.starts_with('/') => "a path",
            (false, _) if value.contains(char::is_whitespace) => "text with spaces",
            (false, _) if value.contains('.') => "a host name or a file name",
            (false, _) => "one word",
        };
        self.veil.hide(value, about)
    }
}
