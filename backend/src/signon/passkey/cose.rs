//! A passkey's public key as COSE (RFC 9053) carries it, and checking a
//! signature with it through ring. Three kinds are taken: ES256 (most
//! phones and keys), `EdDSA` (Ed25519) and RS256 (Windows Hello).

use super::cbor::{Cbor, Field};
use ring::signature::{
    RsaPublicKeyComponents, UnparsedPublicKey, ECDSA_P256_SHA256_ASN1, ED25519,
    RSA_PKCS1_2048_8192_SHA256,
};

/// The algorithms taken, by their COSE numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alg {
    Es256,
    EdDsa,
    Rs256,
}

impl Alg {
    /// Every algorithm taken, in the order a browser is told to prefer.
    #[must_use]
    pub fn all() -> [Alg; 3] {
        [Self::Es256, Self::EdDsa, Self::Rs256]
    }

    /// The COSE number.
    #[must_use]
    pub fn number(self) -> i64 {
        match self {
            Self::Es256 => -7,
            Self::EdDsa => -8,
            Self::Rs256 => -257,
        }
    }

    fn of(number: i64) -> Option<Alg> {
        Self::all().into_iter().find(|alg| alg.number() == number)
    }
}

/// COSE key parameters by number. RSA reuses -1 and -2 for n and e.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Param {
    Kty,
    Alg,
    Crv,
    X,
    Y,
    Modulus,
    Exponent,
}

impl Param {
    fn field(self) -> Field<'static> {
        Field::Number(match self {
            Self::Kty => 1,
            Self::Alg => 3,
            Self::Crv | Self::Modulus => -1,
            Self::X | Self::Exponent => -2,
            Self::Y => -3,
        })
    }
}

/// A public key ready to check signatures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoseKey {
    /// The uncompressed point, 0x04 then x and y.
    Es256(Vec<u8>),
    /// The 32-byte public key.
    EdDsa(Vec<u8>),
    /// The modulus and the exponent.
    Rs256 { modulus: Vec<u8>, exponent: Vec<u8> },
}

impl CoseKey {
    /// The key in COSE `bytes`, if it is one of the kinds taken.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<CoseKey> {
        let map = Cbor::whole(bytes)?;
        let kty = Cbor::number(&map, Param::Kty.field())?;
        let alg = Alg::of(Cbor::number(&map, Param::Alg.field())?)?;
        let coordinate = |param: Param| Cbor::bytes(&map, param.field());
        match (alg, kty) {
            (Alg::Es256, 2) => {
                let (x, y) = (coordinate(Param::X)?, coordinate(Param::Y)?);
                let curve = Cbor::number(&map, Param::Crv.field())?;
                if curve != 1 || x.len() != 32 || y.len() != 32 {
                    return None;
                }
                let mut point = vec![0x04];
                point.extend_from_slice(x);
                point.extend_from_slice(y);
                Some(Self::Es256(point))
            }
            (Alg::EdDsa, 1) => {
                let x = coordinate(Param::X)?;
                let curve = Cbor::number(&map, Param::Crv.field())?;
                (curve == 6 && x.len() == 32).then(|| Self::EdDsa(x.to_vec()))
            }
            (Alg::Rs256, 3) => Some(Self::Rs256 {
                modulus: coordinate(Param::Modulus)?.to_vec(),
                exponent: coordinate(Param::Exponent)?.to_vec(),
            }),
            _ => None,
        }
    }

    /// Whether `signature` over `message` was made by this key.
    #[must_use]
    pub fn verifies(&self, message: &[u8], signature: &[u8]) -> bool {
        match self {
            Self::Es256(point) => UnparsedPublicKey::new(&ECDSA_P256_SHA256_ASN1, point)
                .verify(message, signature)
                .is_ok(),
            Self::EdDsa(key) => UnparsedPublicKey::new(&ED25519, key)
                .verify(message, signature)
                .is_ok(),
            Self::Rs256 { modulus, exponent } => RsaPublicKeyComponents {
                n: modulus,
                e: exponent,
            }
            .verify(&RSA_PKCS1_2048_8192_SHA256, message, signature)
            .is_ok(),
        }
    }
}
