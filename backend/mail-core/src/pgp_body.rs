//! An OpenPGP/MIME body the browser made, checked before it is sent.

use alloc::{
    format,
    string::{String, ToString},
};

use serde_json::Value;

use crate::fields::Fields;
use crate::{Limit, Refused};

/// What the browser encrypted or signed (`admin-ui/app/src/mail/pgp.ts`).
/// The box puts it inside the RFC 3156 structure and adds the headers; it
/// never sees the plain text of an encrypted message, and it cannot change
/// a signed part without the signature failing.
#[derive(Debug, Clone, PartialEq)]
pub enum PgpBody {
    /// `multipart/encrypted`: the armoured `OpenPGP` message.
    Encrypted { armored: String },
    /// `multipart/signed`: the MIME part as it was signed, CRLF line ends,
    /// the armoured detached signature over it, and the hash it used as
    /// `micalg` names it (`pgp-sha256`).
    Signed {
        part: String,
        signature: String,
        micalg: &'static str,
    },
}

impl PgpBody {
    /// `pgp`: `{"mime": "encrypted", "armored"}` or `{"mime": "signed",
    /// "part", "signature"}`. Armour and a signed part are 7-bit text;
    /// nothing else is taken, so nothing here can add a header or a part.
    /// # Errors
    /// When it is neither, or not such text.
    pub fn parse(doc: &Value) -> Result<PgpBody, Refused> {
        let field = |key: &str| Fields::new(doc).text(key).unwrap_or("");
        match field("mime") {
            "encrypted" => Ok(PgpBody::Encrypted {
                armored: Self::armor(field("armored"), "MESSAGE")?,
            }),
            "signed" => {
                let part = field("part");
                if !Self::is_mime_part(part) {
                    return Err(Refused::new(
                        400,
                        "the signed part is not a MIME part in 7-bit text",
                    ));
                }
                let micalg = Self::micalg(field("micalg"))?;
                Ok(PgpBody::Signed {
                    part: part.to_string(),
                    signature: Self::armor(field("signature"), "SIGNATURE")?,
                    micalg,
                })
            }
            _ => Err(Refused::new(400, "pgp.mime is encrypted or signed")),
        }
    }

    fn armor(text: &str, label: &str) -> Result<String, Refused> {
        let text = text.trim().replace("\r\n", "\n").replace('\n', "\r\n");
        let begin = format!("-----BEGIN PGP {label}-----");
        let end = format!("-----END PGP {label}-----");
        if text.len() > Limit::Armored.value()
            || !text.starts_with(&begin)
            || !text.ends_with(&end)
            || !text.is_ascii()
            || !Self::crlf_only(&text)
        {
            return Err(Refused::new(
                400,
                "the encrypted or signed message is not OpenPGP armour",
            ));
        }
        Ok(text)
    }

    fn is_mime_part(part: &str) -> bool {
        !part.is_empty()
            && part.len() <= Limit::Armored.value()
            && part.is_ascii()
            && Self::crlf_only(part)
            && part.to_ascii_lowercase().starts_with("content-type:")
            && part.contains("\r\n\r\n")
    }

    fn micalg(name: &str) -> Result<&'static str, Refused> {
        match name {
            "" | "pgp-sha256" => Ok("pgp-sha256"),
            "pgp-sha384" => Ok("pgp-sha384"),
            "pgp-sha512" => Ok("pgp-sha512"),
            "pgp-sha224" => Ok("pgp-sha224"),
            _ => Err(Refused::new(400, "pgp.micalg names a SHA-2 hash")),
        }
    }

    /// Lines of `text` end in CRLF, and no line is longer than RFC 5322's
    /// 998.
    fn crlf_only(text: &str) -> bool {
        let bytes = text.as_bytes();
        bytes.iter().enumerate().all(|(i, &b)| match b {
            b'\n' => i > 0 && bytes[i - 1] == b'\r',
            b'\r' => bytes.get(i + 1) == Some(&b'\n'),
            _ => true,
        }) && text.split("\r\n").all(|l| l.len() <= 998)
    }
}
