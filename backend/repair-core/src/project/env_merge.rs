//! The environment of a service: the project says how its program runs, the
//! owner's file says what is the owner's.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::made::Made;
use crate::compose_env::ComposeEnv;
use crate::guard::Guard;
use crate::known_word::KnownWord;

/// Puts two environments together.
pub(crate) struct EnvMerge<'a, 'd> {
    guard: &'a Guard,
    made: &'a mut Made<'d>,
}

impl<'a, 'd> EnvMerge<'a, 'd> {
    pub(crate) fn new(guard: &'a Guard, made: &'a mut Made<'d>) -> Self {
        Self { guard, made }
    }

    /// Learn which secrets of `theirs` the owner has a value for, before the
    /// variables are filled in.
    pub(crate) fn learn(&mut self, theirs: &Value, ours: &Value) {
        let ours = ComposeEnv::of(ours);
        for (name, shown) in ComposeEnv::of(theirs).pairs() {
            let own = ours.value(&name).filter(|own| !own.is_empty());
            if let Some(own) = own.filter(|_| Made::is_for(&name)) {
                let inside = shown.strip_prefix("${").unwrap_or_default();
                let end = inside
                    .find(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_'))
                    .unwrap_or_default();
                match &inside[..end] {
                    "" => self.made.keep(&shown, &own),
                    variable => self.made.keep(&["$", variable].concat(), &own),
                }
            }
        }
    }

    /// The settings of `theirs` with the owner's over them.
    pub(crate) fn merged(&mut self, theirs: &Value, ours: &Value) -> Value {
        let ours: Vec<(String, String)> = ComposeEnv::of(ours).pairs();
        let own = |name: &str| ours.iter().find(|(one, _)| one == name).map(|(_, v)| v);
        let mut out = Map::new();
        for (name, shown) in ComposeEnv::of(theirs).pairs() {
            // The owner's password comes in a file, and both at once is an
            // error in the images that know files.
            if own(&[&name, "_FILE"].concat()).is_some() {
                continue;
            }
            let kept = own(&name).filter(|own| !own.is_empty());
            let value = match kept {
                Some(own) if Self::is_owners(&name) || Self::is_open(&shown) => Some(own.clone()),
                kept => self.theirs(&name, &shown).or_else(|| kept.cloned()),
            };
            if let Some(value) = value {
                out.insert(name, Value::String(value));
            }
        }
        for (name, value) in ours {
            out.entry(name).or_insert(Value::String(value));
        }
        Value::Object(out)
    }

    /// The project's value when a stranger's may be used: no example, no
    /// known password, nothing that lets people in or leads out of the app.
    fn theirs(&mut self, name: &str, shown: &str) -> Option<String> {
        if shown.is_empty() || Self::is_account(name) || Self::wants_https(name) {
            return None;
        }
        if Made::is_for(name) && !KnownWord::is_switch(shown) {
            return Some(self.made.of(shown));
        }
        let value = self.made.inside(shown);
        let asked = self.made.veiled(&value);
        let bare = asked.replace("<made>", "");
        let fits = !Self::is_open(&bare) && self.guard.setting(name, &asked, &value).is_ok();
        fits.then_some(value)
    }

    /// A setting that says something of the owner, not of the program.
    fn is_owners(name: &str) -> bool {
        let upper = name.to_ascii_uppercase();
        let is_theirs = [
            "TZ", "TIMEZONE", "LANG", "LOCALE", "URL", "DOMAIN", "HOST", "ORIGIN", "MAIL", "SMTP",
            "NAME", "USER", "TITLE",
        ]
        .iter()
        .any(|word| upper.contains(word));
        is_theirs || Self::wants_https(name) || Self::is_account(name) || Made::is_private(name)
    }

    /// Pages here are plain http on the LAN, where a browser sends no secure
    /// cookie back and nobody could sign in. That stays as the owner has it.
    fn wants_https(name: &str) -> bool {
        let upper = name.to_ascii_uppercase();
        let has = |words: &[&str]| words.iter().any(|word| upper.contains(word));
        (has(&["COOKIE"]) && has(&["SECURE"]))
            || (has(&["FORCE", "REQUIRE", "REDIRECT"]) && has(&["HTTPS", "SSL", "TLS"]))
    }

    /// The account a container should change to. None here can.
    fn is_account(name: &str) -> bool {
        matches!(
            name,
            "PUID" | "PGID" | "UID" | "GID" | "USER_UID" | "USER_GID"
        )
    }

    /// A value that stands for one a person has to write.
    pub(crate) fn is_open(shown: &str) -> bool {
        let lower = shown.to_ascii_lowercase();
        shown.is_empty()
            || (shown.contains('<') && shown.contains('>'))
            || [
                "changeme",
                "change_me",
                "change-me",
                "change this",
                "your_",
                "your-",
                "your ",
                "yourdomain",
                "example.",
                "/path/to",
                "xxxx",
                "replace",
            ]
            .iter()
            .any(|word| lower.contains(word))
    }

    /// The names of `service`'s settings and their values, for a search.
    pub(crate) fn texts(service: &Value) -> Vec<String> {
        let pairs = ComposeEnv::of(service).pairs();
        pairs.into_iter().map(|(_, value)| value.clone()).collect()
    }
}
