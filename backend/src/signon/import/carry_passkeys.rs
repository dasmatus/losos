//! Passkeys: the credential id, the COSE public key (opened, since
//! Authelia seals it too), the counter, the label and the times, with the
//! name the key was made for and the handle Authelia gave its person on
//! that name, so signing in with the passkey alone keeps working there.

use super::carry::Carry;
use super::report::{Kind, Reason, Report};
use super::source::Passkey;
use crate::signon::factor::rows::{PasskeyRow, Rows};
use crate::signon::manage::passkeys::Label;
use crate::signon::passkey::cose::CoseKey;
use crate::signon::passkey::party::Party;
use base64::Engine;

impl Carry {
    pub(super) fn passkeys(&self, rows: &Rows<'_>, report: &mut Report) -> anyhow::Result<()> {
        for key in self.source().passkeys()? {
            *report.passkeys_mut().found_mut() += 1;
            let label = key.label().as_str();
            let row = match self.open_passkey(&key) {
                Ok(row) => row,
                Err(reason) => {
                    report.skip(Kind::Passkey, key.name(), Some(label), reason);
                    continue;
                }
            };
            match rows.passkey(row.id())? {
                Some(kept) if *kept.name() == *key.name() => {
                    *report.passkeys_mut().present_mut() += 1;
                }
                Some(_) => report.skip(Kind::Passkey, key.name(), Some(label), Reason::IdTaken),
                None => {
                    let handle = self.source().handle(key.rp_id(), key.name())?;
                    if rows.carry_passkey(&row, Some(key.rp_id()), handle.as_deref())? {
                        *report.passkeys_mut().carried_mut() += 1;
                    } else {
                        *report.passkeys_mut().present_mut() += 1;
                    }
                }
            }
        }
        Ok(())
    }

    /// `key` as LosOS Login keeps it, or why it cannot be carried.
    fn open_passkey(&self, key: &Passkey) -> Result<PasskeyRow, Reason> {
        if key.legacy() {
            return Err(Reason::LegacyU2f);
        }
        if Party::of(key.rp_id()).is_none_or(|party| *party.id() != *key.rp_id()) {
            return Err(Reason::NoName);
        }
        let id = base64::engine::general_purpose::STANDARD
            .decode(key.kid().trim())
            .map_err(|_| Reason::BadId)?;
        let kid = base64::engine::general_purpose::STANDARD.encode(&id);
        let aad = self.key().scheme().aad(
            "webauthn_credentials",
            "public_key",
            &kid,
            Some(key.rp_id()),
        );
        let cose = self
            .key()
            .open(key.sealed(), &aad)
            .ok_or(Reason::Unreadable)?;
        CoseKey::parse(&cose).ok_or(Reason::KeyKind)?;
        let seconds = |stamp: Option<i64>| stamp.and_then(|at| u64::try_from(at).ok());
        Ok(PasskeyRow::build()
            .id(id)
            .name(key.name().clone())
            .label(Label::clean(key.label()))
            .cose(cose)
            .sign_count(u32::try_from(key.sign_count()).unwrap_or(0))
            .created(seconds(key.created()).unwrap_or(self.now()))
            .used(seconds(key.used()))
            .done())
    }
}
