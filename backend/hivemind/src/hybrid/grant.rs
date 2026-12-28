//! A sign-in grant: the home box checked a person's sign-in and lets one
//! candidate box make a session for them, for at most a minute, with the
//! person's key wrapped to that box's session key. The password never
//! leaves the home box; the candidate only verifies.

use alloc::string::String;
use alloc::vec::Vec;

use super::wrap::KeyWrap;
use super::{HybridSignature, SignPublic, Signer};
use crate::codec::{Reader, Writer};
use crate::error::Error;

/// How strongly the person signed in at home. A candidate makes a
/// session no stronger than this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SessionLevel {
    Password = 1,
    SecondStep = 2,
}

/// The longest a grant may live, in seconds.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
enum Lifetime {
    Max = 60,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(key_wrap), copy(level), set(expires), build)]
pub struct Grant {
    person: String,
    home: u64,
    candidate: u64,
    groups: Vec<String>,
    issued: u64,
    expires: u64,
    nonce: [u8; 32],
    level: SessionLevel,
    key_wrap: Option<KeyWrap>,
}

impl Grant {
    /// The grant and its hybrid signature, as sent.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when signing fails.
    pub fn signed(&self, signer: &Signer) -> Result<Vec<u8>, Error> {
        let body = self.encode();
        let sig = signer.sign(&body)?;
        let mut w = Writer::default();
        w.bytes(&body);
        w.bytes(sig.ecdsa());
        w.bytes(sig.mldsa());
        Ok(w.into_value())
    }

    /// The grant in `bytes`, if `home` signed it for box `me` and it is
    /// live at `now` (Unix seconds).
    ///
    /// # Errors
    /// [`Error::WrongId`] for a bad signature or another box,
    /// [`Error::Expired`] outside its minute, [`Error::Malformed`].
    pub fn verify(bytes: &[u8], home: &SignPublic, me: u64, now: u64) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let body = r.bytes()?;
        let sig = HybridSignature::new(r.bytes()?.to_vec(), r.bytes()?.to_vec());
        r.end()?;
        home.verify(body, &sig)?;
        let grant = Self::decode(body)?;
        if grant.candidate != me {
            return Err(Error::WrongId);
        }
        let span = grant.expires.saturating_sub(grant.issued);
        if now < grant.issued || now >= grant.expires || span > Lifetime::Max as u64 {
            return Err(Error::Expired);
        }
        Ok(grant)
    }

    fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        w.bytes(self.person.as_bytes());
        w.number(self.home);
        w.number(self.candidate);
        w.number(self.groups.len() as u64);
        for g in &self.groups {
            w.bytes(g.as_bytes());
        }
        w.number(self.issued);
        w.number(self.expires);
        w.value_mut().extend_from_slice(&self.nonce);
        w.byte(self.level as u8);
        w.byte(u8::from(self.key_wrap.is_some()));
        if let Some(wrap) = &self.key_wrap {
            wrap.encode_into(&mut w);
        }
        w.into_value()
    }

    fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let text = |raw: &[u8]| String::from_utf8(raw.to_vec()).map_err(|_| Error::Malformed);
        let person = text(r.bytes()?)?;
        let (home, candidate) = (r.number()?, r.number()?);
        let groups = (0..r.number()?)
            .map(|_| text(r.bytes()?))
            .collect::<Result<_, _>>()?;
        let (issued, expires) = (r.number()?, r.number()?);
        let nonce = r.take(32)?.try_into().map_err(|_| Error::Malformed)?;
        let level = match r.byte()? {
            l if l == SessionLevel::Password as u8 => SessionLevel::Password,
            l if l == SessionLevel::SecondStep as u8 => SessionLevel::SecondStep,
            _ => return Err(Error::Malformed),
        };
        let key_wrap = match r.byte()? {
            0 => None,
            1 => Some(KeyWrap::decode_from(&mut r)?),
            _ => return Err(Error::Malformed),
        };
        r.end()?;
        Ok(Self {
            person,
            home,
            candidate,
            groups,
            issued,
            expires,
            nonce,
            level,
            key_wrap,
        })
    }
}
