//! How far this browser is through the first run, kept in a cookie for its
//! session: what the script page keeps in `sessionStorage`
//! (screens/wizard/progress.ts). Never the password, nor the spare key,
//! which has a cookie of its own.

use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};

/// The wizard's steps, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Trust,
    Password,
    Key,
    Passkey,
    Finish,
}

impl Step {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Step::Trust => "trust",
            Step::Password => "password",
            Step::Key => "key",
            Step::Passkey => "passkey",
            Step::Finish => "finish",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Step> {
        Self::all().into_iter().find(|step| step.code() == code)
    }

    pub(crate) fn all() -> [Step; 5] {
        use Step::{Finish, Key, Passkey, Password, Trust};
        [Trust, Password, Key, Passkey, Finish]
    }

    /// Its page's address.
    pub(crate) fn href(self) -> String {
        format!("/basic/setup?step={}", self.code())
    }
}

/// How the last step left this browser signed in: as the person, or with
/// the spare key and why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signed {
    Person,
    PlainHttp,
    NoLogin,
    Address,
}

impl Signed {
    /// The word for it, which is also the end of its message's key.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Signed::Person => "person",
            Signed::PlainHttp => "plainHttp",
            Signed::NoLogin => "noLogin",
            Signed::Address => "address",
        }
    }

    fn from_code(code: &str) -> Option<Signed> {
        [
            Signed::Person,
            Signed::PlainHttp,
            Signed::NoLogin,
            Signed::Address,
        ]
        .into_iter()
        .find(|signed| signed.code() == code)
    }
}

/// The cookie's fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Progress {
    pub(crate) step: Step,
    /// The LosOS Cloud account, once this browser has claimed the box.
    pub(crate) account: Option<String>,
    /// The name made on LosOS Login with it.
    pub(crate) login: Option<String>,
    pub(crate) signed: Option<Signed>,
    /// When the wait for the box to take a password began, in seconds.
    pub(crate) since: Option<u64>,
    /// The claim was sent and its answer never came: the box may have an
    /// owner by now, and tells this browser so for the same password.
    pub(crate) lost: bool,
}

impl Progress {
    pub(crate) fn new(step: Step) -> Progress {
        Progress {
            step,
            account: None,
            login: None,
            signed: None,
            since: None,
            lost: false,
        }
    }

    /// `step:account:login:signed:since`, each empty when there is none, and
    /// `:lost` after a claim without an answer.
    pub(crate) fn parse(value: &str) -> Option<Progress> {
        let kept = value.strip_suffix(":lost");
        let fields: Vec<&str> = kept.unwrap_or(value).split(':').collect();
        let [step, account, login, signed, since] = fields.as_slice() else {
            return None;
        };
        let name = |text: &str| {
            let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"._-".contains(&byte);
            (!text.is_empty() && text.len() <= 64 && text.bytes().all(plain))
                .then(|| text.to_string())
        };
        Some(Progress {
            step: Step::from_code(step)?,
            account: name(account),
            login: name(login),
            signed: Signed::from_code(signed),
            since: since.parse().ok(),
            lost: kept.is_some(),
        })
    }

    fn encode(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}{}",
            self.step.code(),
            self.account.as_deref().unwrap_or_default(),
            self.login.as_deref().unwrap_or_default(),
            self.signed.map_or("", Signed::code),
            self.since.map_or_default(|since| since.to_string()),
            if self.lost { ":lost" } else { "" },
        )
    }

    /// Not `Secure`, as it holds no secret: a browser keeps such a cookie
    /// from a plain http page for good, and setup may move between the two.
    pub(crate) fn cookie(&self) -> String {
        format!(
            "losos_basic_setup={}; Path=/basic; HttpOnly; SameSite=Lax",
            self.encode()
        )
    }

    /// Setup is over in this browser.
    pub(crate) fn gone() -> String {
        "losos_basic_setup=; Path=/basic; Max-Age=0; HttpOnly; SameSite=Lax".to_string()
    }

    /// The box is this browser's, and the last step has yet to sign it in:
    /// every other page waits for that.
    pub(crate) fn unfinished(&self) -> bool {
        self.account.is_some() && self.signed.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cookie_comes_back_as_it_went() {
        let progress = Progress {
            step: Step::Passkey,
            account: Some("notshared".into()),
            login: Some("ma.tus-1_x".into()),
            signed: Some(Signed::PlainHttp),
            since: Some(12),
            lost: true,
        };
        assert_eq!(Progress::parse(&progress.encode()), Some(progress));
        let fresh = Progress::new(Step::Trust);
        assert_eq!(Progress::parse(&fresh.encode()), Some(fresh));
    }

    #[test]
    fn a_cookie_someone_wrote_names_nobody() {
        assert_eq!(Progress::parse("key"), None);
        assert_eq!(Progress::parse("nope::::"), None);
        let odd = Progress::parse("key:<b>:a b:king:x").expect("a step");
        assert_eq!(odd, Progress::new(Step::Key));
    }
}
