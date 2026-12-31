//! What a new command may be.

use alloc::string::String;

use super::guard::Guard;
use super::known_word::KnownWord;
use super::secret::Secret;
use super::Refused;

impl Guard {
    /// The words of a new command or healthcheck, beside the `old` ones:
    /// `asked` with its placeholders, `new` without.
    pub(crate) fn words(
        &self,
        old: &[String],
        asked: &[String],
        new: &[String],
    ) -> Result<(), Refused> {
        Self::keeps_sign_in(old, new)?;
        let mut before = "";
        for (asked, word) in asked.iter().zip(new) {
            if !old.contains(word) {
                self.word(before, asked, word)?;
            }
            before = asked;
        }
        Ok(())
    }

    fn word(&self, before: &str, asked: &str, word: &str) -> Result<(), Refused> {
        if word.contains([';', '|', '&', '$', '`', '<', '>', '(', ')', '\n']) {
            return Err(Refused::Shell);
        }
        if Self::names_no_sign_in(word) {
            return Err(Refused::SignIn);
        }
        let (flag, value) = match asked.split_once('=') {
            Some((flag, value)) if flag.starts_with('-') => (flag, value),
            _ if before.starts_with('-') && !asked.starts_with('-') => (before, asked),
            _ => ("", ""),
        };
        let secret = Secret::named(flag);
        let is_switch = KnownWord::is_switch(value);
        if secret.guards_sign_in() && is_switch {
            return Err(Refused::SignIn);
        }
        let is_made_up = secret.is_likely() && !is_switch && !Self::is_placeholder(value);
        if is_made_up || Self::writes_password(asked) {
            return Err(Refused::WeakSecret);
        }
        self.text(word)
    }

    /// Every flag about signing in or a secret is still there.
    fn keeps_sign_in(old: &[String], new: &[String]) -> Result<(), Refused> {
        let flag = |word: &str| -> String { word.split('=').next().unwrap_or_default().into() };
        let is_kept = old
            .iter()
            .map(|word| flag(word))
            .filter(|word| word.starts_with('-'))
            .filter(|word| {
                let secret = Secret::named(word);
                secret.is_likely() || secret.guards_sign_in()
            })
            .all(|word| new.iter().any(|one| flag(one) == word));
        if is_kept {
            Ok(())
        } else {
            Err(Refused::SignIn)
        }
    }
}
