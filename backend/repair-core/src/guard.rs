//! What a new value may be. OpenCode reads web pages, so its answer is
//! treated as written by a stranger.

use alloc::string::{String, ToString};

use serde_json::Value;

use super::known_word::KnownWord;
use super::outside::Outside;
use super::secret::Secret;
use super::Refused;

/// The checks on the values of one proposal.
pub(crate) struct Guard {
    /// The whole file as it is, where anything already written may be read.
    before: String,
}

/// The longest value a repair may write.
#[derive(Debug, Clone, Copy)]
enum Most {
    ValueChars = 2048,
}

impl Guard {
    pub(crate) fn new(compose: &Value) -> Self {
        Self {
            before: compose.to_string(),
        }
    }

    /// The setting `name`: `asked` with its placeholders, `lifted` without.
    pub(crate) fn setting(&self, name: &str, asked: &str, lifted: &str) -> Result<(), Refused> {
        let secret = Secret::named(name);
        let is_off = KnownWord::is_switch(asked) || Self::opens(asked);
        if secret.guards_sign_in() && is_off {
            return Err(Refused::SignIn);
        }
        if Self::names_no_sign_in(name) {
            return Err(Refused::SignIn);
        }
        let is_file = name.ends_with("_FILE") && asked.starts_with("/run/secrets/");
        if secret.is_likely() && !is_off && !is_file && !Self::is_kept_secret(asked) {
            return Err(Refused::WeakSecret);
        }
        if Self::writes_password(asked) {
            return Err(Refused::WeakSecret);
        }
        self.text(lifted)
    }

    /// Taking the setting `name` away.
    pub(crate) fn removal(name: &str) -> Result<(), Refused> {
        let secret = Secret::named(name);
        if secret.is_likely() || secret.guards_sign_in() {
            return Err(Refused::SignIn);
        }
        Ok(())
    }

    /// Text that leads out of the app, or could reach past its own line.
    pub(crate) fn text(&self, value: &str) -> Result<(), Refused> {
        if value.chars().any(char::is_control) || value.chars().count() > Most::ValueChars as usize
        {
            return Err(Refused::Shape);
        }
        if !Outside::of(value).is_known(&self.before) {
            return Err(Refused::Outside);
        }
        Ok(())
    }

    /// Exactly one placeholder, or an address whose password is one.
    fn is_kept_secret(asked: &str) -> bool {
        Self::is_placeholder(asked)
            || Self::passwords(asked).next().is_some() && !Self::writes_password(asked)
    }

    pub(crate) fn is_placeholder(text: &str) -> bool {
        text.starts_with('<') && text.ends_with('>') && text.matches('<').count() == 1
    }

    /// Whether a password inside an address was made up.
    pub(crate) fn writes_password(asked: &str) -> bool {
        Self::passwords(asked).any(|password| !Self::is_placeholder(password))
    }

    /// The passwords inside `asked`: `scheme://name:HERE@host` and
    /// `password=HERE`.
    fn passwords(asked: &str) -> impl Iterator<Item = &str> {
        let people = asked.split("://").skip(1).filter_map(|rest| {
            let place = rest.split(['/', '?', '#', ' ']).next().unwrap_or(rest);
            place
                .rsplit_once('@')?
                .0
                .split_once(':')
                .map(|(_, password)| password)
        });
        let pairs = asked.split([' ', '&', '?', ';', ',']).filter_map(|pair| {
            pair.split_once('=')
                .filter(|(name, _)| Secret::named(name).is_likely())
                .map(|(_, value)| value)
        });
        people.chain(pairs)
    }

    fn opens(asked: &str) -> bool {
        let asked = asked.to_ascii_lowercase();
        [
            "trust",
            "disable",
            "anonymous",
            "public",
            "open",
            "insecure",
            "everyone",
            "noauth",
        ]
        .iter()
        .any(|word| asked.contains(word))
    }

    /// A setting or a flag that exists to let people in without a password.
    pub(crate) fn names_no_sign_in(name: &str) -> bool {
        let plain: String = name
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|letter| letter.to_ascii_lowercase())
            .collect();
        [
            "noauth",
            "disableauth",
            "authdisabled",
            "withoutauth",
            "skipauth",
            "allowempty",
            "emptypassword",
            "insecure",
            "skipgrant",
            "anonymous",
            "protectedmode",
            "nologin",
            "disablelogin",
            "nopassword",
            "disablesecurity",
        ]
        .iter()
        .any(|word| plain.contains(word))
    }
}
