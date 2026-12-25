//! The tokens of one server, and the rules over all of them.

use alloc::{string::String, vec::Vec};

use rand_core::CryptoRng;
use subtle::ConstantTimeEq;

use super::text::Part;
use super::{CheckedToken, Limit, Presented, TokenRecord, TokenRefusal, TokenView};
use crate::envelope::Refusal;

/// Every token a server knows, oldest first, as `tokens.json` lists them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TokenBook {
    records: Vec<TokenRecord>,
}

/// A token that may make its call.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, take(view))]
pub struct Admitted {
    view: TokenView,
    /// Whether its `last_used` moved, so the book is worth writing back.
    touched: bool,
}

impl From<Vec<TokenRecord>> for TokenBook {
    fn from(records: Vec<TokenRecord>) -> TokenBook {
        TokenBook { records }
    }
}

impl TokenBook {
    #[must_use]
    pub fn records(&self) -> &[TokenRecord] {
        &self.records
    }

    /// Every token, oldest first, without hashes.
    #[must_use]
    pub fn views(&self) -> Vec<TokenView> {
        self.records.iter().map(TokenView::from).collect()
    }

    /// `last_used` is written back at most this often, so a busy terminal
    /// does not rewrite the file on every call.
    const fn touch_secs() -> i64 {
        60
    }

    /// Make a token. Answers its text, the only time it exists outside the
    /// caller.
    ///
    /// # Errors
    /// [`TokenRefusal::Full`].
    pub fn mint(
        &mut self,
        wanted: &CheckedToken<'_>,
        now: i64,
        random: &mut impl CryptoRng,
    ) -> Result<(String, TokenView), TokenRefusal> {
        if self.records.len() >= Limit::Tokens.count() {
            return Err(TokenRefusal::Full);
        }
        let id = loop {
            let id = Part::Id.draw(random);
            if !self.records.iter().any(|record| *record.id() == id) {
                break id;
            }
        };
        let token = Presented::write(&id, &Part::Secret.draw(random));
        let record = wanted.record(id, Presented::hash_of(&token), now);
        let view = TokenView::from(&record);
        self.records.push(record);
        Ok((token, view))
    }

    /// Remove the token `id`.
    ///
    /// # Errors
    /// [`TokenRefusal::NotFound`].
    pub fn revoke(&mut self, id: &str) -> Result<(), TokenRefusal> {
        let before = self.records.len();
        self.records.retain(|record| *record.id() != id);
        if self.records.len() == before {
            return Err(TokenRefusal::NotFound);
        }
        Ok(())
    }

    /// The token, when it is known, live, bound to `signer` and its scope
    /// allows `method`.
    /// # Errors
    /// Every failure but scope is the same [`Refusal::Token`], so a caller
    /// learns nothing of which part failed.
    pub fn authenticate(
        &mut self,
        token: &Presented<'_>,
        signer: &str,
        method: &str,
        now: i64,
    ) -> Result<Admitted, Refusal> {
        let hash = token.hash();
        let record = self
            .records
            .iter_mut()
            .find(|record| *record.id() == token.id())
            .ok_or(Refusal::Token)?;
        if !bool::from(record.sha256().as_bytes().ct_eq(hash.as_bytes())) {
            return Err(Refusal::Token);
        }
        if record.expires().is_some_and(|at| now >= at) {
            return Err(Refusal::Token);
        }
        if !record.fingerprint().eq_ignore_ascii_case(signer) {
            return Err(Refusal::Token);
        }
        if !record.scope().allows(method) {
            return Err(Refusal::Scope);
        }
        let view = TokenView::from(&*record);
        let touched = record
            .last_used()
            .is_none_or(|at| now - at >= Self::touch_secs());
        if touched {
            record.set_last_used(Some(now));
        }
        Ok(Admitted { view, touched })
    }
}
