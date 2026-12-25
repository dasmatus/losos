//! The first round trip: everything a gateway says about itself that can be
//! checked without its TPM's help.

use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};

use super::wire::Field;
use super::{Anchors, Hello, PassportFields, Refusal, Settings};
use crate::gateway::ekcert::{Certificate, EkCert};
use crate::gateway::passport::{Owner, PassportError, Statement};
use crate::gateway::pin::TlsPin;
use crate::gateway::tpm::Public;

/// What the box asked: the gateway's URL and the nonce it sent there.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Asked<'a> {
    url: &'a str,
    nonce: &'a str,
}

/// A gateway that passed everything short of the TPM round trip.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get)]
pub struct Introduced {
    statement: Statement,
    owner: Owner,
    settings: String,
    /// The endorsement key's SHA-256 name in hex: the TPM's identity, which
    /// a disabled gateway is remembered by.
    ek_id: String,
    /// The pin of the gateway's TLS key: the box's later requests to it
    /// are made with that key pinned.
    tls_key: String,
    ek: Public,
    ak_name: Vec<u8>,
}

impl Introduced {
    /// Check what the gateway said about itself in [`Hello`]. Whether its
    /// passport is signed, and by whom, is `verify`'s to say.
    ///
    /// # Errors
    /// Why the gateway is not trusted.
    pub fn check(
        asked: Asked<'_>,
        hello: &Hello,
        anchors: &Anchors,
        verify: impl FnOnce(&PassportFields) -> Result<(Statement, Owner), PassportError>,
    ) -> Result<Introduced, Refusal> {
        let settings = Settings::read(hello.settings())?;
        let (statement, owner) = verify(settings.passport()).map_err(Refusal::Passport)?;
        if *statement.url() != asked.url.trim_end_matches('/') {
            return Err(Refusal::WrongUrl {
                named: statement.into_url(),
                asked: asked.url.to_string(),
            });
        }
        hello.check_nonce(asked.nonce, statement.edge_key())?;
        settings
            .fees()
            .check(statement.owner_payouts(), anchors.payouts())?;
        let (ek, ak) = hello.tpm().certified_keys(anchors)?;
        Ok(Introduced {
            ek_id: hex::encode(ek.name()?),
            ak_name: ak.name()?,
            statement,
            owner,
            settings: hello.settings().clone(),
            tls_key: hello.tls_key().clone(),
            ek,
        })
    }
}

impl Settings {
    fn read(text: &str) -> Result<Settings, Refusal> {
        let settings: Settings = serde_json::from_str(text).map_err(Refusal::malformed)?;
        if settings.version() != 1 {
            return Err(Refusal::malformed(format!(
                "settings version {}",
                settings.version()
            )));
        }
        Ok(settings)
    }
}

impl Hello {
    /// What the gateway signs with its Ed25519 key to show it holds it, and
    /// which TLS key its front door presents.
    #[must_use]
    pub fn nonce_message(nonce: &str, tls_key: &str) -> String {
        format!("losos-gateway-nonce-v2\n{nonce}\n{tls_key}\n")
    }

    /// That `edge_key`, the passport's, signed `nonce` and the TLS key.
    fn check_nonce(&self, nonce: &str, edge_key: &str) -> Result<(), Refusal> {
        let key_bytes: [u8; 32] = Field::new("the edge key", edge_key)
            .hex()?
            .try_into()
            .map_err(|_| Refusal::malformed("the edge key"))?;
        let key = ed25519_dalek::VerifyingKey::from_bytes(&key_bytes)
            .map_err(|_| Refusal::malformed("the edge key is not an Ed25519 key"))?;
        let signature: [u8; 64] = Field::new("the nonce signature", self.nonce_signature())
            .hex()?
            .try_into()
            .map_err(|_| Refusal::NonceSignature)?;
        if !TlsPin::new(self.tls_key()).is_well_formed() {
            return Err(Refusal::malformed("the TLS key is not a SHA-256 pin"));
        }
        key.verify_strict(
            Self::nonce_message(nonce, self.tls_key()).as_bytes(),
            &ed25519_dalek::Signature::from_bytes(&signature),
        )
        .map_err(|_| Refusal::NonceSignature)
    }
}

impl super::TpmIdentity {
    /// The endorsement key and the attestation key, once the maker's
    /// certificate for the first leads to a maker the box knows.
    fn certified_keys(&self, anchors: &Anchors) -> Result<(Public, Public), Refusal> {
        let ek = Public::from_tpm2b(&Field::new("the EK", self.ek_public()).hex()?)?;
        let ak = Public::from_tpm2b(&Field::new("the AK", self.ak_public()).hex()?)?;
        ak.check_attestation_key()
            .map_err(|e| Refusal::UnknownTpm(e.to_string()))?;
        let cert = EkCert::parse(&Field::new("the EK certificate", self.ek_cert()).base64()?)?;
        let mut chain = self
            .ek_chain()
            .iter()
            .map(|text| {
                let der = Field::new("an EK chain certificate", text).base64()?;
                Ok(EkCert::parse(&der)?)
            })
            .collect::<Result<Vec<Certificate>, Refusal>>()?;
        chain.extend(anchors.tpm_intermediates().iter().cloned());
        EkCert::new(&cert).certifies(&ek)?;
        EkCert::new(&cert).chains_to(&chain, anchors.tpm_roots())?;
        Ok((ek, ak))
    }
}
