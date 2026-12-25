//! The second round trip: a secret only the certified TPM can open, and
//! what its quote says about the machine it sits in.

use alloc::string::{String, ToString};

use rand_core::CryptoRng;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use super::wire::Field;
use super::{Anchors, AttestAnswer, AttestRequest, Introduced, Measured, Refusal};
use crate::gateway::tpm::{Attest, Credential, Public, QuoteSignature};

/// The secret a box keeps between the two round trips.
#[derive(losos_fields::Fields)]
#[fields(copy)]
pub struct Challenge {
    secret: [u8; 32],
}

/// A gateway the box trusts, as of this check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(image), take(image))]
pub struct Verdict {
    image: String,
    /// The TPM's boot counter: a change means the gateway rebooted.
    reset_count: u32,
}

impl Introduced {
    /// Make the credential for [`AttestRequest`]: only the TPM holding the
    /// endorsement key, with the attestation key loaded, can open it.
    ///
    /// # Errors
    /// Why the gateway is not trusted.
    pub fn challenge(
        &self,
        nonce: &str,
        rng: &mut impl CryptoRng,
    ) -> Result<(Challenge, AttestRequest), Refusal> {
        let mut secret = [0u8; 32];
        rng.fill_bytes(&mut secret);
        let credential = Credential::make(self.ek(), self.ak_name(), &secret, rng)
            .map_err(|e| Refusal::UnknownTpm(e.to_string()))?;
        Ok((
            Challenge { secret },
            AttestRequest::new(nonce.to_string(), hex::encode(credential.to_file())),
        ))
    }

    /// Judge the answer to the challenge. The attestation key's name went
    /// into the credential, so only its TPM could have opened the secret.
    ///
    /// # Errors
    /// Why the gateway is not trusted.
    pub fn judge(
        &self,
        nonce: &str,
        challenge: &Challenge,
        answer: &AttestAnswer,
        ak_public: &str,
        anchors: &Anchors,
    ) -> Result<Verdict, Refusal> {
        let ak = Public::from_tpm2b(&Field::new("the AK", ak_public).hex()?)?;
        if ak.name()? != *self.ak_name() {
            return Err(Refusal::Forged(
                "the attestation key changed between the two requests",
            ));
        }
        let secret = Field::new("the secret", answer.secret()).hex()?;
        if !bool::from(secret.ct_eq(&challenge.secret)) {
            return Err(Refusal::Forged(
                "the attestation key is not in the certified TPM",
            ));
        }
        let attest = answer.quote(&ak)?;
        if *attest.extra_data() != Measured::qualifying_data(nonce, self.statement().edge_key()) {
            return Err(Refusal::Forged(
                "the quote is not for this nonce and edge key",
            ));
        }
        let measured = Measured::read(&attest, answer)?;
        if measured.settings() != Measured::expected_pcr15(self.settings()) {
            return Err(Refusal::Tainted);
        }
        Ok(Verdict {
            image: measured.image(answer, anchors)?.name().clone(),
            reset_count: attest.reset_count(),
        })
    }
}

impl AttestAnswer {
    /// The quote, once `ak` proves to have signed it.
    fn quote(&self, ak: &Public) -> Result<Attest, Refusal> {
        let attest = Field::new("the quote", self.attest()).hex()?;
        let signature = Field::new("the quote's signature", self.signature()).hex()?;
        QuoteSignature::parse(&signature)?
            .verify(ak, &attest)
            .map_err(|_| Refusal::Forged("the quote is not signed by the attestation key"))?;
        Ok(Attest::parse(&attest)?)
    }
}
