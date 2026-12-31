//! Which settings hold a secret, by their names.

/// A setting's name, or a flag's.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Secret<'a>(&'a str);

impl<'a> Secret<'a> {
    pub(crate) fn named(name: &'a str) -> Self {
        Self(name)
    }

    /// Whether the name says that its value is a secret. Broad on purpose:
    /// a value hidden for nothing costs a hint, a secret shown is gone.
    pub(crate) fn is_likely(self) -> bool {
        let name = self.0.to_ascii_uppercase();
        [
            "PASS", "PWD", "SECRET", "TOKEN", "KEY", "SALT", "CRED", "PRIVATE", "AUTH", "COOKIE",
            "HASH", "CERT", "SEED", "SIGN", "LICENSE", "LICENCE", "JWT", "OTP", "PIN", "PEPPER",
            "WEBHOOK", "DSN",
        ]
        .iter()
        .any(|word| name.contains(word))
    }

    /// Whether the name belongs to the way people sign in to the service.
    pub(crate) fn guards_sign_in(self) -> bool {
        let name = self.0.to_ascii_uppercase();
        [
            "AUTH",
            "LOGIN",
            "PASS",
            "PWD",
            "ANON",
            "SECUR",
            "VERIFY",
            "SIGNUP",
            "SIGN_UP",
            "REGISTER",
            "REGISTRATION",
            "GUEST",
            "ADMIN",
            "TRUST",
            "PROTECT",
            "ACL",
            "PUBLIC",
        ]
        .iter()
        .any(|word| name.contains(word))
    }
}
