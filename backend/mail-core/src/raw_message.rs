//! The whole message for an OpenPGP/MIME body, built here (RFC 3156).

use alloc::{format, string::String, vec::Vec};
use core::fmt::Write as _;

use crate::{Address, Encoded, PgpBody};

/// The headers and the message ids the message needs besides the body.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(build)]
pub struct Envelope<'a> {
    from: &'a Address,
    to: &'a [String],
    cc: &'a [String],
    subject: &'a str,
    /// RFC 5322 date, e.g. `Thu, 22 Oct 2026 10:00:00 +0000`.
    date: &'a str,
    /// `<...@domain>`.
    message_id: &'a str,
    in_reply_to: &'a [String],
    references: &'a [String],
    /// The `Autocrypt:` header's folded value.
    autocrypt: Option<&'a str>,
}

impl Envelope<'_> {
    /// Headers, then a `multipart/encrypted` with the version part and the
    /// armour, or a `multipart/signed` with the part as it was signed and
    /// the signature. `boundary` must not occur in the body.
    #[must_use]
    pub fn to_bytes(&self, body: &PgpBody, boundary: &str) -> Vec<u8> {
        let mut out = self.headers();
        match body {
            PgpBody::Encrypted { armored } => Self::encrypted(&mut out, armored, boundary),
            PgpBody::Signed {
                part,
                signature,
                micalg,
            } => Self::signed(&mut out, part, signature, micalg, boundary),
        }
        out.into_bytes()
    }

    fn ids(list: &[String]) -> String {
        list.iter()
            .map(|id| format!("<{}>", id.trim_matches(['<', '>'])))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn headers(&self) -> String {
        let mut out = String::new();
        let from = Address::mailbox(self.from.name().as_deref(), self.from.email());
        let _ = write!(out, "From: {from}\r\n");
        let _ = write!(out, "To: {}\r\n", self.to.join(", "));
        if !self.cc.is_empty() {
            let _ = write!(out, "Cc: {}\r\n", self.cc.join(", "));
        }
        let _ = write!(out, "Subject: {}\r\n", Encoded::words(self.subject));
        let _ = write!(out, "Date: {}\r\n", self.date);
        let _ = write!(out, "Message-ID: {}\r\n", self.message_id);
        if !self.in_reply_to.is_empty() {
            let _ = write!(out, "In-Reply-To: {}\r\n", Self::ids(self.in_reply_to));
            let _ = write!(out, "References: {}\r\n", Self::ids(self.references));
        }
        if let Some(a) = self.autocrypt {
            let _ = write!(out, "Autocrypt:{a}\r\n");
        }
        out.push_str("MIME-Version: 1.0\r\n");
        out
    }

    fn encrypted(out: &mut String, armored: &str, boundary: &str) {
        let _ = write!(
            out,
            "Content-Type: multipart/encrypted;\r\n protocol=\"application/pgp-encrypted\";\r\n boundary=\"{boundary}\"\r\n\r\n"
        );
        out.push_str("This is an OpenPGP/MIME encrypted message (RFC 4880 and 3156)\r\n");
        let _ = write!(out, "--{boundary}\r\n");
        out.push_str("Content-Type: application/pgp-encrypted\r\n");
        out.push_str("Content-Description: PGP/MIME version identification\r\n\r\n");
        out.push_str("Version: 1\r\n\r\n");
        let _ = write!(out, "--{boundary}\r\n");
        out.push_str("Content-Type: application/octet-stream; name=\"encrypted.asc\"\r\n");
        out.push_str("Content-Description: OpenPGP encrypted message\r\n");
        out.push_str("Content-Disposition: inline; filename=\"encrypted.asc\"\r\n\r\n");
        out.push_str(armored);
        let _ = write!(out, "\r\n\r\n--{boundary}--\r\n");
    }

    fn signed(out: &mut String, part: &str, signature: &str, micalg: &str, boundary: &str) {
        let _ = write!(
            out,
            "Content-Type: multipart/signed; micalg={micalg};\r\n protocol=\"application/pgp-signature\";\r\n boundary=\"{boundary}\"\r\n\r\n"
        );
        out.push_str("This is an OpenPGP/MIME signed message (RFC 4880 and 3156)\r\n");
        let _ = write!(out, "--{boundary}\r\n");
        // Byte for byte: the CRLF before the next delimiter belongs to the
        // delimiter, not to the part (RFC 2046 5.1.1).
        out.push_str(part);
        let _ = write!(out, "\r\n--{boundary}\r\n");
        out.push_str("Content-Type: application/pgp-signature; name=\"signature.asc\"\r\n");
        out.push_str("Content-Description: OpenPGP digital signature\r\n");
        out.push_str("Content-Disposition: attachment; filename=\"signature.asc\"\r\n\r\n");
        out.push_str(signature);
        let _ = write!(out, "\r\n\r\n--{boundary}--\r\n");
    }
}
